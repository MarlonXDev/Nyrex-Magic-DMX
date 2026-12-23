use crate::model::*;
use crate::patch::{Edit, Op, Seg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Role {
    #[default]
    Watch,
    Operate,
    Edit,
    Custom,
}

impl Role {
    pub const PRESETS: [Role; 3] = [Role::Watch, Role::Operate, Role::Edit];
    pub fn key(self) -> &'static str {
        match self {
            Role::Watch => "ses.role_watch",
            Role::Operate => "ses.role_operate",
            Role::Edit => "ses.role_edit",
            Role::Custom => "ses.role_custom",
        }
    }
    pub fn tip(self) -> &'static str {
        match self {
            Role::Watch => "ses.role_watch_tip",
            Role::Operate => "ses.role_operate_tip",
            Role::Edit => "ses.role_edit_tip",
            Role::Custom => "ses.role_custom_tip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Rights {
    pub operate: bool,
    pub master: bool,
    pub fixtures: bool,
    pub functions: bool,
    pub console: bool,
    pub shows: bool,
    pub stage: bool,
    pub outputs: bool,
}

impl Rights {
    pub fn of(role: Role) -> Rights {
        let e = role == Role::Edit;
        Rights { operate: role != Role::Watch, master: e, fixtures: e, functions: e, console: e, shows: e, stage: e, outputs: false }
    }

    pub fn role(&self) -> Role {
        Role::PRESETS.into_iter().find(|r| Rights::of(*r) == *self).unwrap_or(Role::Custom)
    }

    pub fn all() -> Rights {
        Rights { outputs: true, ..Rights::of(Role::Edit) }
    }

    pub fn fields(&mut self) -> [(&'static str, &mut bool); 8] {
        [
            ("ses.r_operate", &mut self.operate),
            ("ses.r_master", &mut self.master),
            ("ses.r_fixtures", &mut self.fixtures),
            ("ses.r_functions", &mut self.functions),
            ("ses.r_console", &mut self.console),
            ("ses.r_shows", &mut self.shows),
            ("ses.r_stage", &mut self.stage),
            ("ses.r_outputs", &mut self.outputs),
        ]
    }

    pub fn edits(&self) -> bool {
        self.fixtures || self.functions || self.console || self.shows || self.stage || self.outputs
    }

    pub fn allows(&self, op: &Op) -> bool {
        match op.head() {
            "fixtures" => self.fixtures,
            "functions" | "palettes" => self.functions,
            "console" | "hotkeys" => self.console,
            "shows" => self.shows,
            "stage" => {
                self.stage
                    && op.path.len() > 1
                    && !matches!(op.path.get(1), Some(Seg::Key(k)) if k == "model")
                    && !matches!(op.edit, Edit::Order(_) if op.path.len() == 1)
            }
            "universes" => self.outputs,
            "bpm" => self.operate,
            "name" => false,
            _ => false,
        }
    }
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or_default().to_string()
}

pub fn redact(p: &Project, outputs: bool) -> Project {
    let mut p = p.clone();
    p.stage.model = None;
    for a in p.shows.iter_mut().filter_map(|s| s.audio.as_mut()) {
        a.path = file_name(&a.path);
    }
    for f in &mut p.functions {
        if let FunctionBody::PixelMap(m) = &mut f.body {
            m.image = file_name(&m.image);
        }
    }
    if !outputs {
        for u in &mut p.universes {
            u.outputs.clear();
            u.input = None;
        }
    }
    p
}

pub fn protect(before: &Project, after: &mut Project, rights: &Rights) {
    after.stage.model = before.stage.model.clone();
    for s in &mut after.shows {
        let old = before.shows.iter().find(|o| o.id == s.id).and_then(|o| o.audio.as_ref());
        match (&mut s.audio, old) {
            (Some(a), Some(o)) => a.path = o.path.clone(),
            (a, None) => *a = None,
            _ => {}
        }
    }
    for f in &mut after.functions {
        if let FunctionBody::PixelMap(m) = &mut f.body {
            m.image = match before.function(f.id).map(|o| &o.body) {
                Some(FunctionBody::PixelMap(o)) => o.image.clone(),
                _ => String::new(),
            };
        }
    }
    if !rights.outputs {
        after.universes = before.universes.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::{apply_project, diff_project};

    fn secret_project() -> Project {
        let mut p = Project::default();
        p.stage.model =
            Some(StageModel { path: "C:\\Unity\\World\\world.fbx".into(), scale: 1.0, offset: [0.0; 3], rotation: 0.0, brightness: 1.0 });
        p.shows.push(Show {
            id: 5,
            name: "S".into(),
            length: 10.0,
            tracks: vec![],
            audio: Some(AudioTrack { path: "C:\\Users\\me\\Music\\song.mp3".into(), offset: 0.0, volume: 1.0, mute: false }),
        });
        p.functions.push(Function {
            id: 6,
            name: "Pix".into(),
            fade_in: 0.0,
            fade_out: 0.0,
            body: FunctionBody::PixelMap(PixelMapParams { image: "D:\\img\\logo.png".into(), ..Default::default() }),
        });
        p
    }

    #[test]
    fn guests_never_see_paths_or_the_world() {
        let p = secret_project();
        let text = redact(&p, false).to_json().unwrap();
        for s in ["Unity", "world.fbx", "Users", "D:", "127.0.0.1"] {
            assert!(!text.contains(s), "{s}");
        }
        assert!(text.contains("song.mp3"));
        assert!(redact(&p, true).to_json().unwrap().contains("127.0.0.1"));
        assert!(!redact(&p, true).to_json().unwrap().contains("Unity"));
    }

    #[test]
    fn guest_edits_cannot_touch_host_files() {
        let p = secret_project();
        let seen = redact(&p, false);
        let mut edited = seen.clone();
        edited.stage.haze = 0.9;
        edited.shows[0].name = "New".into();
        edited.shows[0].audio.as_mut().unwrap().path = "/etc/passwd".into();
        let mut host = p.clone();
        apply_project(&mut host, &diff_project(&seen, &edited));
        protect(&p, &mut host, &Rights::of(Role::Edit));
        assert_eq!(host.shows[0].name, "New");
        assert_eq!(host.stage.haze, 0.9);
        assert_eq!(host.stage.model, p.stage.model);
        assert_eq!(host.shows[0].audio, p.shows[0].audio);
        assert_eq!(host.universes, p.universes);
    }

    #[test]
    fn roles_limit_what_goes_through() {
        let a = secret_project();
        let mut b = a.clone();
        b.functions[0].name = "x".into();
        b.universes[0].name = "y".into();
        let mut m = a.clone();
        m.stage.model = None;
        let ops = diff_project(&a, &b);
        let count = |r: Rights| ops.iter().filter(|o| r.allows(o)).count();
        assert_eq!(count(Rights::of(Role::Watch)), 0);
        assert_eq!(count(Rights::of(Role::Operate)), 0);
        assert_eq!(count(Rights::of(Role::Edit)), 1);
        assert_eq!(count(Rights::all()), 2);
        assert!(diff_project(&a, &m).iter().all(|o| !Rights::all().allows(o)));
        assert_eq!(Rights::of(Role::Edit).role(), Role::Edit);
        assert_eq!(Rights::all().role(), Role::Custom);
    }
}
