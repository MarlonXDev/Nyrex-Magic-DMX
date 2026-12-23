use crate::model::Project;
use crate::patch::{self, Edit, Op, Seg};
use std::collections::HashSet;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Fixtures,
    Functions,
    Palettes,
    Console,
    Shows,
    Stage,
    Outputs,
    Hotkeys,
    Project,
}

impl Section {
    pub fn of(head: &str) -> Section {
        match head {
            "fixtures" => Section::Fixtures,
            "functions" => Section::Functions,
            "palettes" => Section::Palettes,
            "console" => Section::Console,
            "shows" => Section::Shows,
            "stage" => Section::Stage,
            "universes" => Section::Outputs,
            "hotkeys" => Section::Hotkeys,
            _ => Section::Project,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Section::Fixtures => "tab.fixtures",
            Section::Functions => "tab.functions",
            Section::Palettes => "pal.title",
            Section::Console => "tab.console",
            Section::Shows => "tab.show",
            Section::Stage => "tab.stage",
            Section::Outputs => "tab.io",
            Section::Hotkeys => "settings.hotkeys",
            Section::Project => "hist.project",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Added,
    Changed,
    Removed,
    Blind,
}

impl Action {
    pub fn key(self) -> &'static str {
        match self {
            Action::Added => "hist.added",
            Action::Changed => "hist.changed",
            Action::Removed => "hist.removed",
            Action::Blind => "hist.blind",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct What {
    pub section: Section,
    pub action: Action,
    pub name: String,
    pub more: usize,
    target: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Author {
    pub id: u32,
    pub name: String,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub n: u64,
    pub author: Author,
    pub time: i64,
    pub what: What,
    pub fwd: Vec<Op>,
    pub back: Vec<Op>,
    pub undone: bool,
    last: Instant,
    press: u64,
}

#[derive(Default)]
pub struct History {
    pub entries: Vec<Entry>,
    redo: Vec<u64>,
    next: u64,
    sealed: bool,
    pub changed: u64,
}

const MAX_ENTRIES: usize = 500;
const MAX_OPS: usize = 60_000;
const MERGE: Duration = Duration::from_millis(1200);

fn target(op: &Op, fine: bool) -> String {
    let is_item = |s: &Seg| matches!(s, Seg::Item(_));
    let at = if fine { op.path.iter().rposition(is_item) } else { op.path.iter().position(is_item) };
    let n = at.map(|i| i + 1).unwrap_or(op.path.len().min(2));
    op.path[..n]
        .iter()
        .map(|s| match s {
            Seg::Key(k) => k.clone(),
            Seg::Idx(i) => i.to_string(),
            Seg::Item(k) => format!("#{k}"),
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn name_of(p: &Project, op: &Op) -> Option<String> {
    let id = op.path.iter().find_map(|s| if let Seg::Item(k) = s { Some(k.as_str()) } else { None });
    let num: Option<u32> = id.and_then(|k| k.split(':').next()).and_then(|k| k.parse().ok());
    match op.head() {
        "fixtures" => p.fixtures.iter().find(|x| Some(x.id) == num).map(|x| x.name.clone()),
        "functions" => p.functions.iter().find(|x| Some(x.id) == num).map(|x| x.name.clone()),
        "palettes" => p.palettes.iter().find(|x| Some(x.id) == num).map(|x| x.name.clone()),
        "shows" => p.shows.iter().find(|x| Some(x.id) == num).map(|x| x.name.clone()),
        "stage" => num.and_then(|n| p.fixture(n)).map(|x| x.name.clone()),
        "console" => match num {
            Some(n) => p.console.pages.iter().flat_map(|g| g.widgets.iter()).find(|w| w.id == n).map(|w| w.caption.clone()),
            None => op.path.iter().find_map(|s| if let Seg::Idx(i) = s { p.console.pages.get(*i).map(|g| g.name.clone()) } else { None }),
        },
        "universes" => op.path.iter().find_map(|s| if let Seg::Idx(i) = s { p.universes.get(*i).map(|u| u.name.clone()) } else { None }),
        "name" => Some(p.name.clone()),
        _ => None,
    }
}

pub fn describe(before: &Project, after: &Project, ops: &[Op]) -> What {
    let Some(first) = ops.first() else {
        return What { section: Section::Project, action: Action::Changed, name: String::new(), more: 0, target: String::new() };
    };
    let whole = first.path.iter().filter(|s| matches!(s, Seg::Item(_))).count() == 1 && matches!(first.path.last(), Some(Seg::Item(_)));
    let action = match (&first.edit, whole) {
        (Edit::Insert { .. }, true) => Action::Added,
        (Edit::Del, true) => Action::Removed,
        _ => Action::Changed,
    };
    let name = name_of(after, first).or_else(|| name_of(before, first)).unwrap_or_default();
    let targets: HashSet<String> = ops.iter().map(|o| target(o, false)).collect();
    What { section: Section::of(first.head()), action, name, more: targets.len().saturating_sub(1), target: target(first, true) }
}

fn only_sets(ops: &[Op]) -> bool {
    ops.iter().all(|o| matches!(o.edit, Edit::Set(_)))
}

fn merge_latest(old: &[Op], new: Vec<Op>) -> Vec<Op> {
    let mut v = old.to_vec();
    if only_sets(old) && only_sets(&new) {
        let paths: HashSet<&Vec<Seg>> = new.iter().map(|o| &o.path).collect();
        v.retain(|o| !paths.contains(&o.path));
    }
    v.extend(new);
    v
}

fn same_ops(a: &[Op], b: &[Op]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

impl History {
    pub fn record_remote(&mut self, author: Author, before: &Project, after: &Project, fwd: Vec<Op>, back: Vec<Op>) {
        let own = |e: &&mut Entry| e.author.id == author.id;
        if let Some(e) = self.entries.iter_mut().rev().filter(own).find(|e| !e.undone).filter(|e| same_ops(&e.back, &fwd)) {
            e.undone = true;
        } else if let Some(e) = self.entries.iter_mut().rev().filter(own).take_while(|e| e.undone).find(|e| same_ops(&e.fwd, &fwd)) {
            e.undone = false;
        } else {
            return self.record(author, before, after, fwd, back, 0);
        }
        self.sealed = true;
        self.changed += 1;
    }

    pub fn record(&mut self, author: Author, before: &Project, after: &Project, fwd: Vec<Op>, back: Vec<Op>, press: u64) {
        if fwd.is_empty() {
            return;
        }
        let what = describe(before, after, &fwd);
        self.push(author, what, fwd, back, press);
    }

    pub fn push(&mut self, author: Author, what: What, fwd: Vec<Op>, back: Vec<Op>, press: u64) {
        self.changed += 1;
        let now = Instant::now();
        let time = chrono::Local::now().timestamp();
        let own = author.id;
        self.redo.retain(|n| self.entries.iter().any(|e| e.n == *n && e.author.id != own));
        if let Some(e) = self.entries.last_mut().filter(|e| !e.undone && e.author.id == author.id) {
            let same_press = press != 0 && e.press == press;
            let fresh = now.duration_since(e.last) < MERGE && e.what.action == Action::Changed && what.action == Action::Changed;
            if !self.sealed && (same_press || (fresh && e.what.target == what.target)) {
                e.fwd = merge_latest(&e.fwd, fwd);
                e.back = merge_latest(&back, std::mem::take(&mut e.back));
                e.last = now;
                e.time = time;
                if e.what.action == Action::Changed {
                    e.what.name = what.name;
                }
                e.what.more = e.fwd.iter().map(|o| target(o, false)).collect::<HashSet<_>>().len().saturating_sub(1);
                return;
            }
        }
        self.sealed = false;
        self.next += 1;
        self.entries.push(Entry { n: self.next, author, time, what, fwd, back, undone: false, last: now, press });
        let mut total: usize = self.entries.iter().map(|e| e.fwd.len() + e.back.len()).sum();
        while self.entries.len() > MAX_ENTRIES || (total > MAX_OPS && self.entries.len() > 1) {
            let e = self.entries.remove(0);
            total -= e.fwd.len() + e.back.len();
        }
    }

    pub fn seal(&mut self) {
        self.sealed = true;
    }

    pub fn blind(&mut self, author: Author, fwd: Vec<Op>, back: Vec<Op>) {
        if !fwd.is_empty() {
            let more = fwd.iter().map(|o| target(o, false)).collect::<HashSet<_>>().len();
            let what = What { section: Section::Project, action: Action::Blind, name: String::new(), more, target: String::new() };
            self.push(author, what, fwd, back, 0);
        }
    }

    pub fn can_undo(&self, me: u32) -> bool {
        self.entries.iter().any(|e| e.author.id == me && !e.undone)
    }

    pub fn can_redo(&self, me: u32) -> bool {
        self.redo.iter().any(|n| self.entries.iter().any(|e| e.n == *n && e.author.id == me && e.undone))
    }

    fn others_after(&self, idx: usize) -> Vec<&Vec<Seg>> {
        let me = self.entries[idx].author.id;
        self.entries[idx + 1..].iter().filter(|e| e.author.id != me && !e.undone).flat_map(|e| e.fwd.iter().map(|o| &o.path)).collect()
    }

    fn free_ops(&self, idx: usize, ops: &[Op]) -> Vec<Op> {
        let taken = self.others_after(idx);
        ops.iter().filter(|o| !taken.iter().any(|p| patch::overlaps(p, &o.path))).cloned().collect()
    }

    pub fn undo(&mut self, me: u32, p: &mut Project) -> bool {
        let Some(i) = self.entries.iter().rposition(|e| e.author.id == me && !e.undone) else { return false };
        let ops = self.free_ops(i, &self.entries[i].back);
        patch::apply_project(p, &ops);
        self.entries[i].undone = true;
        self.redo.push(self.entries[i].n);
        self.sealed = true;
        self.changed += 1;
        true
    }

    pub fn redo(&mut self, me: u32, p: &mut Project) -> bool {
        while let Some(n) = self.redo.pop() {
            let Some(i) = self.entries.iter().position(|e| e.n == n && e.author.id == me && e.undone) else { continue };
            let ops = self.free_ops(i, &self.entries[i].fwd);
            patch::apply_project(p, &ops);
            self.entries[i].undone = false;
            self.sealed = true;
            self.changed += 1;
            return true;
        }
        false
    }

    pub fn toggle(&mut self, n: u64, p: &mut Project) -> bool {
        let Some(e) = self.entries.iter_mut().find(|e| e.n == n) else { return false };
        let ops = if e.undone { &e.fwd } else { &e.back };
        patch::apply_project(p, ops);
        e.undone = !e.undone;
        self.redo.retain(|x| *x != n);
        self.sealed = true;
        self.changed += 1;
        true
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.redo.clear();
        self.sealed = true;
        self.changed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use crate::patch::diff_project;

    fn who(id: u32) -> Author {
        Author { id, name: format!("P{id}"), color: [0; 3] }
    }

    fn edit(h: &mut History, p: &mut Project, id: u32, press: u64, f: impl FnOnce(&mut Project)) {
        let a = p.clone();
        f(p);
        h.record(who(id), &a, p, diff_project(&a, p), diff_project(p, &a), press);
    }

    fn start() -> Project {
        let mut p = Project::default();
        for i in 1..=3 {
            p.functions.push(Function {
                id: i,
                name: format!("Fn{i}"),
                fade_in: 0.0,
                fade_out: 0.0,
                body: FunctionBody::Collection { members: vec![] },
            });
        }
        p
    }

    #[test]
    fn undo_only_touches_own_changes() {
        let mut p = start();
        let mut h = History::default();
        edit(&mut h, &mut p, 0, 1, |p| p.functions[0].fade_in = 1.0);
        edit(&mut h, &mut p, 5, 2, |p| p.functions[1].fade_in = 2.0);
        edit(&mut h, &mut p, 0, 3, |p| p.functions[2].fade_in = 3.0);
        assert!(h.undo(0, &mut p));
        assert!(h.undo(0, &mut p));
        assert!(!h.undo(0, &mut p));
        assert_eq!(p.functions.iter().map(|f| f.fade_in).collect::<Vec<_>>(), [0.0, 2.0, 0.0]);
        assert!(h.redo(0, &mut p));
        assert_eq!(p.functions[0].fade_in, 1.0);
        assert!(h.redo(0, &mut p));
        assert_eq!(p.functions[2].fade_in, 3.0);
        assert!(!h.can_redo(0));
    }

    #[test]
    fn undo_keeps_what_somebody_else_changed_later() {
        let mut p = start();
        let mut h = History::default();
        edit(&mut h, &mut p, 0, 1, |p| {
            p.functions[0].fade_in = 1.0;
            p.functions[0].name = "Mine".into();
        });
        edit(&mut h, &mut p, 5, 2, |p| p.functions[0].fade_in = 9.0);
        h.undo(0, &mut p);
        assert_eq!((p.functions[0].fade_in, p.functions[0].name.as_str()), (9.0, "Fn1"));
    }

    #[test]
    fn undo_of_somebody_else_marks_the_entry() {
        let mut p = start();
        let mut h = History::default();
        let mut step = |p: &mut Project, v: f32| {
            let a = p.clone();
            p.functions[0].fade_in = v;
            h.record_remote(who(4), &a, p, diff_project(&a, p), diff_project(p, &a));
            h.entries.iter().map(|e| e.undone).collect::<Vec<_>>()
        };
        assert_eq!(step(&mut p, 5.0), [false]);
        assert_eq!(step(&mut p, 0.0), [true]);
        assert_eq!(step(&mut p, 5.0), [false]);
    }

    #[test]
    fn a_drag_is_one_step() {
        let mut p = start();
        let mut h = History::default();
        for i in 1..=20 {
            edit(&mut h, &mut p, 0, 7, |p| p.functions[0].fade_in = i as f32);
        }
        assert_eq!(h.entries.len(), 1);
        assert_eq!(h.entries[0].fwd.len(), 1);
        h.undo(0, &mut p);
        assert_eq!(p.functions[0].fade_in, 0.0);
    }

    #[test]
    fn single_entries_can_be_reverted_and_restored() {
        let mut p = start();
        let mut h = History::default();
        edit(&mut h, &mut p, 0, 1, |p| {
            p.functions.remove(0);
        });
        edit(&mut h, &mut p, 3, 2, |p| p.bpm = 99.0);
        assert_eq!(h.entries[0].what.action, Action::Removed);
        assert_eq!(h.entries[0].what.name, "Fn1");
        let n = h.entries[0].n;
        h.toggle(n, &mut p);
        assert_eq!(p.functions.iter().map(|f| f.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(p.bpm, 99.0);
        h.toggle(n, &mut p);
        assert_eq!(p.functions.len(), 2);
    }

    #[test]
    fn merged_structural_steps_revert_cleanly() {
        let mut p = start();
        let orig = p.clone();
        let mut h = History::default();
        edit(&mut h, &mut p, 0, 4, |p| {
            p.functions.remove(1);
        });
        edit(&mut h, &mut p, 0, 4, |p| p.functions[0].name = "x".into());
        edit(&mut h, &mut p, 0, 4, |p| p.functions.push(Function { id: 9, ..p.functions[0].clone() }));
        edit(&mut h, &mut p, 0, 4, |p| p.functions[2].name = "y".into());
        let after = p.clone();
        assert_eq!(h.entries.len(), 1);
        h.undo(0, &mut p);
        assert_eq!(p, orig);
        h.redo(0, &mut p);
        assert_eq!(p, after);
    }
}
