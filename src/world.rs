use bevy::{mesh::VertexAttributeValues, prelude::*};
use std::collections::{HashMap, VecDeque};

/// Collisioni sui triangoli della mappa, indicizzati in celle XZ da 4 m.
#[derive(Resource, Default)]
pub struct Col(HashMap<(i32, i32), Vec<[Vec3; 3]>>);
const C: f32 = 4.0;
fn cell(v: f32) -> i32 { (v / C).floor() as i32 }

impl Col {
    pub fn add(&mut self, m: &Mesh, t: &GlobalTransform) {
        let Some(VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
        let idx: Vec<usize> = match m.indices() { Some(i) => i.iter().collect(), None => (0..p.len()).collect() };
        for f in idx.chunks_exact(3) {
            let v = [f[0], f[1], f[2]].map(|i| t.transform_point(p[i].into()));
            let (a, b) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
            // scarta i triangoli giganti di sfondo
            if (b - a).max_element() > 300.0 { continue }
            for x in cell(a.x)..=cell(b.x) { for z in cell(a.z)..=cell(b.z) { self.0.entry((x, z)).or_default().push(v) } }
        }
    }
    /// raggio corto (< 4 m orizzontali) oppure verticale
    fn ray(&self, o: Vec3, d: Vec3, max: f32) -> Option<f32> {
        let e = o + d * max;
        let mut best: Option<f32> = None;
        for x in cell(o.x.min(e.x))..=cell(o.x.max(e.x)) { for z in cell(o.z.min(e.z))..=cell(o.z.max(e.z)) {
            for [a, b, c] in self.0.get(&(x, z)).into_iter().flatten() {
                let (e1, e2) = (*b - *a, *c - *a);
                let p = d.cross(e2);
                let det = e1.dot(p);
                if det.abs() < 1e-7 { continue }
                let s = o - *a;
                let u = s.dot(p) / det;
                let q = s.cross(e1);
                let v = d.dot(q) / det;
                let t = e2.dot(q) / det;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < best.unwrap_or(max) { best = Some(t) }
            }
        }}
        best
    }
    /// Passo da `p` (piedi) lungo `d` orizzontale: nuova posizione se libero.
    pub fn step(&self, p: Vec3, d: Vec3) -> Option<Vec3> {
        let len = d.length();
        if len < 1e-5 { return None }
        if [0.7, 1.4].iter().any(|h| self.ray(p + Vec3::Y * *h, d / len, len + 0.3).is_some()) { return None }
        let o = p + d + Vec3::Y * 1.2;
        let y = o.y - self.ray(o, Vec3::NEG_Y, 3.0)?;
        ((y - p.y).abs() <= 0.6).then(|| vec3(o.x, y, o.z))
    }
    /// BFS su griglia da 0,5 m; restituisce il percorso fino alla meta.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let key = |p: Vec3| ((p.x * 2.0).round() as i32, p.y.round() as i32, (p.z * 2.0).round() as i32);
        let mut nodes = vec![(from, 0usize)];
        let mut seen = HashMap::from([(key(from), ())]);
        let mut q = VecDeque::from([0usize]);
        while let Some(i) = q.pop_front() {
            let p = nodes[i].0;
            if p.distance(to) < 1.5 {
                let (mut out, mut j) = (vec![], i);
                while j != 0 { out.push(nodes[j].0); j = nodes[j].1 }
                out.reverse();
                return out;
            }
            for d in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                if let Some(n) = self.step(p, d * 0.5) {
                    if nodes.len() < 60000 && seen.insert(key(n), ()).is_none() { q.push_back(nodes.len()); nodes.push((n, i)) }
                }
            }
        }
        vec![]
    }
}
