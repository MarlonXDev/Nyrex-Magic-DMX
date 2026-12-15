use glam::{EulerRot, Mat4, Vec3};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default, Clone)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub colors: Vec<[u8; 4]>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.positions.iter();
        let first = Vec3::from(*it.next()?);
        let (mut lo, mut hi) = (first, first);
        for p in it {
            let v = Vec3::from(*p);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        Some((lo, hi))
    }

    fn push_tri_mesh(&mut self, pos: &[Vec3], idx: &[u32], m: Mat4, color: [u8; 4]) {
        let base = self.positions.len() as u32;
        for p in pos {
            let w = m.transform_point3(*p);
            self.positions.push(w.to_array());
            self.colors.push(color);
        }
        let flip = m.determinant() < 0.0;
        for t in idx.chunks_exact(3) {
            if t.iter().any(|i| *i as usize >= pos.len()) {
                continue;
            }
            if flip {
                self.indices.extend_from_slice(&[base + t[0], base + t[2], base + t[1]]);
            } else {
                self.indices.extend_from_slice(&[base + t[0], base + t[1], base + t[2]]);
            }
        }
    }
}

pub const MAX_TRIANGLES: usize = 12_000_000;

pub fn load(path: &Path) -> Result<MeshData, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mesh = match ext.as_str() {
        "fbx" => load_fbx(&std::fs::read(path).map_err(|e| e.to_string())?)?,
        "glb" | "gltf" => load_gltf(path)?,
        "obj" => load_obj(path)?,
        _ => return Err(format!("unsupported file type .{ext}")),
    };
    if mesh.indices.is_empty() {
        return Err("the file contains no meshes".into());
    }
    if mesh.triangles() > MAX_TRIANGLES {
        return Err(format!("the model has {} million triangles, the limit is 12 million", mesh.triangles() / 1_000_000));
    }
    Ok(mesh)
}

fn grey() -> [u8; 4] {
    [180, 180, 186, 255]
}

fn to_u8(c: [f32; 3]) -> [u8; 4] {
    [(c[0].clamp(0.0, 1.0) * 255.0) as u8, (c[1].clamp(0.0, 1.0) * 255.0) as u8, (c[2].clamp(0.0, 1.0) * 255.0) as u8, 255]
}

fn load_obj(path: &Path) -> Result<MeshData, String> {
    let opts = tobj::LoadOptions { triangulate: true, single_index: true, ..Default::default() };
    let (models, mats) = tobj::load_obj(path, &opts).map_err(|e| e.to_string())?;
    let mats = mats.unwrap_or_default();
    let mut out = MeshData::default();
    for m in models {
        let pos: Vec<Vec3> = m.mesh.positions.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect();
        let color = m.mesh.material_id.and_then(|i| mats.get(i)).and_then(|mt| mt.diffuse).map(to_u8).unwrap_or_else(grey);
        out.push_tri_mesh(&pos, &m.mesh.indices, Mat4::IDENTITY, color);
    }
    Ok(out)
}

fn image_average(img: &gltf::image::Data) -> Option<[f32; 3]> {
    use gltf::image::Format;
    let ch = match img.format {
        Format::R8G8B8 => 3,
        Format::R8G8B8A8 => 4,
        _ => return None,
    };
    let n = img.pixels.len() / ch;
    if n == 0 {
        return None;
    }
    let step = (n / 4096).max(1);
    let (mut r, mut g, mut b, mut k) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut i = 0;
    while i < n {
        let o = i * ch;
        let lin = |v: u8| (v as f32 / 255.0).powf(2.2);
        r += lin(img.pixels[o]);
        g += lin(img.pixels[o + 1]);
        b += lin(img.pixels[o + 2]);
        k += 1.0;
        i += step;
    }
    Some([(r / k).powf(1.0 / 2.2), (g / k).powf(1.0 / 2.2), (b / k).powf(1.0 / 2.2)])
}

fn load_gltf(path: &Path) -> Result<MeshData, String> {
    let (doc, buffers, images) = gltf::import(path).map_err(|e| e.to_string())?;
    let mut out = MeshData::default();
    let scene = doc.default_scene().or_else(|| doc.scenes().next()).ok_or("the file has no scene")?;
    let mut stack: Vec<(gltf::Node, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let m = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if let Some(mesh) = node.mesh() {
            for prim in mesh.primitives() {
                if prim.mode() != gltf::mesh::Mode::Triangles {
                    continue;
                }
                let reader = prim.reader(|b| buffers.get(b.index()).map(|d| &d.0[..]));
                let Some(pos) = reader.read_positions() else { continue };
                let pos: Vec<Vec3> = pos.map(Vec3::from).collect();
                let idx: Vec<u32> = match reader.read_indices() {
                    Some(i) => i.into_u32().collect(),
                    None => (0..pos.len() as u32).collect(),
                };
                let pbr = prim.material().pbr_metallic_roughness();
                let f = pbr.base_color_factor();
                let mut c = [f[0], f[1], f[2]];
                if let Some(tex) = pbr.base_color_texture() {
                    if let Some(avg) = images.get(tex.texture().source().index()).and_then(image_average) {
                        c = [c[0] * avg[0], c[1] * avg[1], c[2] * avg[2]];
                    }
                }
                out.push_tri_mesh(&pos, &idx, m, to_u8(c));
            }
        }
        for child in node.children() {
            stack.push((child, m));
        }
    }
    Ok(out)
}

#[derive(Debug, Clone)]
enum Prop {
    Int(i64),
    Float(f64),
    Str(String),
    Floats(Vec<f64>),
    Ints(Vec<i64>),
    Other,
}

#[derive(Debug, Default)]
struct Node {
    name: String,
    props: Vec<Prop>,
    children: Vec<Node>,
}

impl Node {
    fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }
    fn id(&self) -> Option<i64> {
        match self.props.first() {
            Some(Prop::Int(v)) => Some(*v),
            _ => None,
        }
    }
    fn str_at(&self, i: usize) -> Option<&str> {
        match self.props.get(i) {
            Some(Prop::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }
    fn num_at(&self, i: usize) -> Option<f64> {
        match self.props.get(i) {
            Some(Prop::Float(v)) => Some(*v),
            Some(Prop::Int(v)) => Some(*v as f64),
            _ => None,
        }
    }
    fn p70(&self, key: &str) -> Option<&Node> {
        self.child("Properties70")?.children.iter().find(|p| p.str_at(0) == Some(key))
    }
    fn vec3(&self, key: &str) -> Option<Vec3> {
        let p = self.p70(key)?;
        Some(Vec3::new(p.num_at(4)? as f32, p.num_at(5)? as f32, p.num_at(6)? as f32))
    }
}

struct Reader<'a> {
    d: &'a [u8],
    pos: usize,
    wide: bool,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).filter(|e| *e <= self.d.len()).ok_or("the FBX file is cut off")?;
        let s = &self.d[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn off(&mut self) -> Result<u64, String> {
        if self.wide {
            self.u64()
        } else {
            Ok(self.u32()? as u64)
        }
    }

    fn array(&mut self, size: usize) -> Result<Vec<u8>, String> {
        let len = self.u32()? as usize;
        let enc = self.u32()?;
        let clen = self.u32()? as usize;
        let raw = self.take(clen)?;
        let data = if enc == 1 {
            miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(raw, len.saturating_mul(size).max(1))
                .map_err(|_| "a compressed block in the FBX file is broken".to_string())?
        } else {
            raw.to_vec()
        };
        if data.len() < len * size {
            return Err("an array in the FBX file is too short".into());
        }
        Ok(data)
    }

    fn prop(&mut self) -> Result<Prop, String> {
        let t = self.u8()?;
        Ok(match t {
            b'Y' => Prop::Int(i16::from_le_bytes(self.take(2)?.try_into().unwrap()) as i64),
            b'C' => Prop::Int(self.u8()? as i64),
            b'I' => Prop::Int(i32::from_le_bytes(self.take(4)?.try_into().unwrap()) as i64),
            b'L' => Prop::Int(i64::from_le_bytes(self.take(8)?.try_into().unwrap())),
            b'F' => Prop::Float(f32::from_le_bytes(self.take(4)?.try_into().unwrap()) as f64),
            b'D' => Prop::Float(f64::from_le_bytes(self.take(8)?.try_into().unwrap())),
            b'f' => Prop::Floats(self.array(4)?.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64).collect()),
            b'd' => Prop::Floats(self.array(8)?.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()),
            b'i' => Prop::Ints(self.array(4)?.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap()) as i64).collect()),
            b'l' => Prop::Ints(self.array(8)?.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect()),
            b'b' => {
                self.array(1)?;
                Prop::Other
            }
            b'S' | b'R' => {
                let n = self.u32()? as usize;
                let b = self.take(n)?;
                if t == b'S' {
                    Prop::Str(String::from_utf8_lossy(b).to_string())
                } else {
                    Prop::Other
                }
            }
            _ => return Err(format!("unknown FBX property type {}", t as char)),
        })
    }

    fn node(&mut self, depth: usize) -> Result<Option<Node>, String> {
        if depth > 64 {
            return Err("the FBX file is nested too deeply".into());
        }
        let end = self.off()? as usize;
        let count = self.off()?;
        let _len = self.off()?;
        let nl = self.u8()? as usize;
        if end == 0 {
            return Ok(None);
        }
        if end > self.d.len() || end < self.pos {
            return Err("the FBX file has a broken record".into());
        }
        let name = String::from_utf8_lossy(self.take(nl)?).to_string();
        let mut props = Vec::new();
        for _ in 0..count {
            props.push(self.prop()?);
        }
        let mut children = Vec::new();
        while self.pos < end {
            match self.node(depth + 1)? {
                Some(n) => children.push(n),
                None => break,
            }
        }
        self.pos = end;
        Ok(Some(Node { name, props, children }))
    }
}

fn parse_fbx(data: &[u8]) -> Result<Node, String> {
    if data.len() < 27 || !data.starts_with(b"Kaydara FBX Binary") {
        if data.starts_with(b"; FBX") || data.iter().take(200).all(|b| b.is_ascii()) {
            return Err("this is a text FBX file; export it as binary FBX".into());
        }
        return Err("this is not an FBX file".into());
    }
    let version = u32::from_le_bytes(data[23..27].try_into().unwrap());
    let mut r = Reader { d: data, pos: 27, wide: version >= 7500 };
    let mut root = Node::default();
    while r.pos + 13 < data.len() {
        match r.node(0)? {
            Some(n) => root.children.push(n),
            None => break,
        }
    }
    Ok(root)
}

fn euler(v: Vec3) -> Mat4 {
    Mat4::from_euler(EulerRot::ZYX, v.z.to_radians(), v.y.to_radians(), v.x.to_radians())
}

fn load_fbx(data: &[u8]) -> Result<MeshData, String> {
    let root = parse_fbx(data)?;
    let settings = root.child("GlobalSettings");
    let up = settings.and_then(|s| s.p70("UpAxis")).and_then(|p| p.num_at(4)).unwrap_or(1.0) as i32;
    let up_sign = settings.and_then(|s| s.p70("UpAxisSign")).and_then(|p| p.num_at(4)).unwrap_or(1.0) as f32;
    let unit = settings.and_then(|s| s.p70("UnitScaleFactor")).and_then(|p| p.num_at(4)).unwrap_or(1.0) as f32 / 100.0;
    let objects = root.child("Objects").ok_or("the FBX file has no objects")?;
    let mut geoms: HashMap<i64, &Node> = HashMap::new();
    let mut models: HashMap<i64, &Node> = HashMap::new();
    let mut materials: HashMap<i64, [f32; 3]> = HashMap::new();
    for o in &objects.children {
        let Some(id) = o.id() else { continue };
        match o.name.as_str() {
            "Geometry" if o.str_at(2) == Some("Mesh") => {
                geoms.insert(id, o);
            }
            "Model" => {
                models.insert(id, o);
            }
            "Material" => {
                let c = o.vec3("DiffuseColor").or_else(|| o.vec3("Diffuse")).unwrap_or(Vec3::splat(0.7));
                let f = o.p70("DiffuseFactor").and_then(|p| p.num_at(4)).unwrap_or(1.0) as f32;
                materials.insert(id, (c * f.clamp(0.0, 1.0).max(0.4)).to_array());
            }
            _ => {}
        }
    }
    let mut parent: HashMap<i64, i64> = HashMap::new();
    let mut geo_models: Vec<(i64, i64)> = Vec::new();
    let mut model_mat: HashMap<i64, [f32; 3]> = HashMap::new();
    if let Some(conns) = root.child("Connections") {
        for c in &conns.children {
            if c.name != "C" || c.str_at(0) != Some("OO") {
                continue;
            }
            let (Some(child), Some(par)) = (c.num_at(1).map(|v| v as i64), c.num_at(2).map(|v| v as i64)) else { continue };
            if geoms.contains_key(&child) && models.contains_key(&par) {
                geo_models.push((child, par));
            } else if models.contains_key(&child) && models.contains_key(&par) {
                parent.insert(child, par);
            } else if let Some(col) = materials.get(&child) {
                if models.contains_key(&par) {
                    model_mat.entry(par).or_insert(*col);
                }
            }
        }
    }
    let local = |m: &Node| -> Mat4 {
        let t = m.vec3("Lcl Translation").unwrap_or(Vec3::ZERO);
        let r = m.vec3("Lcl Rotation").unwrap_or(Vec3::ZERO);
        let s = m.vec3("Lcl Scaling").unwrap_or(Vec3::ONE);
        let pre = m.vec3("PreRotation").unwrap_or(Vec3::ZERO);
        let post = m.vec3("PostRotation").unwrap_or(Vec3::ZERO);
        Mat4::from_translation(t) * euler(pre) * euler(r) * euler(post).inverse() * Mat4::from_scale(s)
    };
    let mut global_cache: HashMap<i64, Mat4> = HashMap::new();
    fn global(
        id: i64,
        models: &HashMap<i64, &Node>,
        parent: &HashMap<i64, i64>,
        local: &dyn Fn(&Node) -> Mat4,
        cache: &mut HashMap<i64, Mat4>,
        depth: usize,
    ) -> Mat4 {
        if let Some(m) = cache.get(&id) {
            return *m;
        }
        let own = models.get(&id).map(|m| local(m)).unwrap_or(Mat4::IDENTITY);
        let g = match parent.get(&id) {
            Some(p) if depth < 128 => global(*p, models, parent, local, cache, depth + 1) * own,
            _ => own,
        };
        cache.insert(id, g);
        g
    }
    let axis = match (up, up_sign < 0.0) {
        (2, false) => Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        (2, true) => Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2),
        (0, _) => Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2),
        _ => Mat4::IDENTITY,
    };
    let world = Mat4::from_scale(Vec3::splat(unit)) * axis;
    let mut out = MeshData::default();
    let mut tri_cache: HashMap<i64, (Vec<Vec3>, Vec<u32>)> = HashMap::new();
    for (gid, mid) in geo_models {
        let Some(g) = geoms.get(&gid) else { continue };
        if !tri_cache.contains_key(&gid) {
            let verts: Vec<Vec3> = match g.child("Vertices").and_then(|v| v.props.first()) {
                Some(Prop::Floats(f)) => f.chunks_exact(3).map(|c| Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)).collect(),
                _ => continue,
            };
            let pvi: &[i64] = match g.child("PolygonVertexIndex").and_then(|v| v.props.first()) {
                Some(Prop::Ints(i)) => i,
                _ => continue,
            };
            let mut idx = Vec::with_capacity(pvi.len() * 2);
            let mut poly: Vec<u32> = Vec::new();
            for &v in pvi {
                let (i, end) = if v < 0 { ((-v - 1) as u32, true) } else { (v as u32, false) };
                poly.push(i);
                if end {
                    for k in 1..poly.len().saturating_sub(1) {
                        idx.extend_from_slice(&[poly[0], poly[k], poly[k + 1]]);
                    }
                    poly.clear();
                }
            }
            tri_cache.insert(gid, (verts, idx));
        }
        let Some(model) = models.get(&mid) else { continue };
        let geo_t = model.vec3("GeometricTranslation").unwrap_or(Vec3::ZERO);
        let geo_r = model.vec3("GeometricRotation").unwrap_or(Vec3::ZERO);
        let geo_s = model.vec3("GeometricScaling").unwrap_or(Vec3::ONE);
        let geo = Mat4::from_translation(geo_t) * euler(geo_r) * Mat4::from_scale(geo_s);
        let m = world * global(mid, &models, &parent, &local, &mut global_cache, 0) * geo;
        let color = model_mat.get(&mid).copied().map(to_u8).unwrap_or_else(grey);
        let (verts, idx) = &tri_cache[&gid];
        out.push_tri_mesh(verts, idx, m, color);
        if out.triangles() > MAX_TRIANGLES {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct T {
        name: &'static str,
        props: Vec<u8>,
        n: u32,
        kids: Vec<T>,
    }

    fn write(t: &T, pos: usize) -> Vec<u8> {
        let mut body = vec![t.name.len() as u8];
        body.extend_from_slice(t.name.as_bytes());
        body.extend_from_slice(&t.props);
        let mut cur = pos + 12 + body.len();
        let mut kids = Vec::new();
        for k in &t.kids {
            let b = write(k, cur);
            cur += b.len();
            kids.extend_from_slice(&b);
        }
        if !t.kids.is_empty() {
            kids.extend_from_slice(&[0u8; 13]);
        }
        let end = pos + 12 + body.len() + kids.len();
        let mut out = (end as u32).to_le_bytes().to_vec();
        out.extend_from_slice(&t.n.to_le_bytes());
        out.extend_from_slice(&(t.props.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
        out.extend_from_slice(&kids);
        out
    }

    #[test]
    fn parses_tiny_fbx() {
        let mut verts = vec![b'd'];
        verts.extend_from_slice(&9u32.to_le_bytes());
        verts.extend_from_slice(&0u32.to_le_bytes());
        verts.extend_from_slice(&72u32.to_le_bytes());
        for v in [0.0f64, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 100.0, 0.0] {
            verts.extend_from_slice(&v.to_le_bytes());
        }
        let mut pvi = vec![b'i'];
        pvi.extend_from_slice(&3u32.to_le_bytes());
        pvi.extend_from_slice(&0u32.to_le_bytes());
        pvi.extend_from_slice(&12u32.to_le_bytes());
        for v in [0i32, 1, -3] {
            pvi.extend_from_slice(&v.to_le_bytes());
        }
        let mut gprops = vec![b'L'];
        gprops.extend_from_slice(&10i64.to_le_bytes());
        for s in ["g\0\x01Geometry", "Mesh"] {
            gprops.push(b'S');
            gprops.extend_from_slice(&(s.len() as u32).to_le_bytes());
            gprops.extend_from_slice(s.as_bytes());
        }
        let mut mprops = vec![b'L'];
        mprops.extend_from_slice(&20i64.to_le_bytes());
        let mut cprops = Vec::new();
        cprops.push(b'S');
        cprops.extend_from_slice(&2u32.to_le_bytes());
        cprops.extend_from_slice(b"OO");
        for v in [10i64, 20] {
            cprops.push(b'L');
            cprops.extend_from_slice(&v.to_le_bytes());
        }
        let objects = T {
            name: "Objects",
            props: vec![],
            n: 0,
            kids: vec![
                T {
                    name: "Geometry",
                    props: gprops,
                    n: 3,
                    kids: vec![
                        T { name: "Vertices", props: verts, n: 1, kids: vec![] },
                        T { name: "PolygonVertexIndex", props: pvi, n: 1, kids: vec![] },
                    ],
                },
                T { name: "Model", props: mprops, n: 1, kids: vec![] },
            ],
        };
        let conns = T { name: "Connections", props: vec![], n: 0, kids: vec![T { name: "C", props: cprops, n: 3, kids: vec![] }] };
        let mut file = b"Kaydara FBX Binary  \0\x1a\0".to_vec();
        file.extend_from_slice(&7400u32.to_le_bytes());
        let o = write(&objects, file.len());
        file.extend_from_slice(&o);
        let c = write(&conns, file.len());
        file.extend_from_slice(&c);
        file.extend_from_slice(&[0u8; 13]);
        let mesh = load_fbx(&file).unwrap();
        assert_eq!(mesh.triangles(), 1);
        let (lo, hi) = mesh.bounds().unwrap();
        assert!((hi.x - lo.x - 1.0).abs() < 1e-4, "{lo} {hi}");
    }

    #[test]
    fn loads_obj() {
        let dir = std::env::temp_dir().join("nmdx_obj_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("t.obj");
        std::fs::write(&p, "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        let m = load(&p).unwrap();
        assert_eq!(m.triangles(), 2);
        assert!(load(&dir.join("x.abc")).is_err());
        assert!(load_fbx(b"not fbx").is_err());
    }
}

#[cfg(test)]
mod real_files {
    #[test]
    #[ignore]
    fn load_samples() {
        for f in std::fs::read_dir("/tmp/fbx").unwrap() {
            let p = f.unwrap().path();
            match super::load(&p) {
                Ok(m) => {
                    let (lo, hi) = m.bounds().unwrap();
                    println!("{}: {} tris, {:?} .. {:?}", p.display(), m.triangles(), lo, hi);
                }
                Err(e) => println!("{}: ERROR {e}", p.display()),
            }
        }
    }
}
