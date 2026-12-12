mod story;
mod world;
use bevy::{anti_alias::fxaa::Fxaa, core_pipeline::tonemapping::Tonemapping, pbr::{DistanceFog, FogFalloff}, post_process::bloom::Bloom, prelude::*, camera::Hdr};
use story::S;

/// Blender (Z in alto) -> Bevy (Y in alto)
fn b(x: f32, y: f32, z: f32) -> Vec3 { vec3(x, z, -y) }
fn start() -> Vec3 { b(-66.0, 47.5, -8.7) }

#[derive(Resource)]
struct Game { n: usize, t: f32, beat: f32, mask: bool, walk: bool, path: Vec<Vec3>, plan: bool, dirty: bool, yaw: f32, pitch: f32, pos: Vec3, foe: Vec3, trail: Vec<Vec3>, ready: bool }
impl Game {
    fn go(&mut self, id: &str) {
        self.n = S.iter().position(|n| n.id == id).unwrap_or(0);
        if id == "a" { self.pos = start(); self.mask = false; self.yaw = -1.57 }
        if id == "gu" { self.mask = true }
        self.walk = S[self.n].goal.is_some();
        self.plan = self.walk;
        self.foe = self.pos;
        self.trail.clear();
        self.t = 0.0;
        self.dirty = true;
    }
}
#[derive(Component)] struct Player;
#[derive(Component)] struct Torch;
#[derive(Component)] struct Foe;
#[derive(Component)] struct Beacon;
#[derive(Component)] struct Panel;
#[derive(Component)] struct Hud;
#[derive(Component)] struct Bar;
#[derive(Component)] struct Pick(&'static str);

#[bevy_main]
pub fn main() {
    // un panic deve chiudere il processo: winit non può ricreare l'event loop
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| { error!("PANIC: {i}"); hook(i); std::process::exit(1) }));
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(world::Col::default())
        .insert_resource(Game { n: 0, t: 0.0, beat: 0.0, mask: false, walk: false, path: vec![], plan: false, dirty: true, yaw: -1.57, pitch: 0.0, pos: start(), foe: start(), trail: vec![], ready: false })
        .add_systems(Startup, setup)
        .add_systems(Update, (load, (input, play, ui).chain()))
        .run();
    std::process::exit(0);
}

fn setup(mut c: Commands, a: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    c.spawn(WorldAssetRoot(a.load(GltfAssetLabel::Scene(0).from_asset("map.glb"))));
    c.spawn((Player, Camera3d::default(), Hdr, Tonemapping::TonyMcMapface, Bloom::NATURAL, Fxaa::default(), Msaa::Off,
        DistanceFog { color: Color::srgb(0.01, 0.013, 0.016), falloff: FogFalloff::Exponential { density: 0.035 }, ..default() },
        AmbientLight { color: Color::srgb(0.5, 0.6, 0.8), brightness: 60.0, ..default() }, Transform::default(),
        children![(Torch, SpotLight { intensity: 900_000.0, range: 45.0, outer_angle: 0.55, inner_angle: 0.25, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.92, 0.8), ..default() }, Transform::from_xyz(0.2, -0.2, 0.0))]));
    for (x, y, z) in [(84.2, -43.5, -3.7), (96.7, -27.2, -3.9), (47.3, 23.3, -4.0), (7.9, 28.2, 3.6), (-44.6, 52.4, -2.6), (-35.0, 42.4, -4.0), (-67.7, 42.5, -5.2), (-58.6, 52.4, -2.6), (-43.1, 67.3, 16.9)] {
        c.spawn((PointLight { intensity: 250_000.0, range: 25.0, color: Color::srgb(1.0, 0.65, 0.3), ..default() }, Transform::from_translation(b(x, y, z - 0.3))));
    }
    let body = meshes.add(Capsule3d::new(0.28, 1.25));
    let eye = meshes.add(Sphere::new(0.035));
    let black = mats.add(StandardMaterial { base_color: Color::BLACK, perceptual_roughness: 1.0, ..default() });
    let red = mats.add(StandardMaterial { emissive: LinearRgba::rgb(40.0, 0.5, 0.5), ..default() });
    c.spawn((Foe, Mesh3d(body), MeshMaterial3d(black), Transform::default(), Visibility::Hidden, children![
        (Mesh3d(eye.clone()), MeshMaterial3d(red.clone()), Transform::from_xyz(-0.1, 0.65, -0.27)),
        (Mesh3d(eye), MeshMaterial3d(red), Transform::from_xyz(0.1, 0.65, -0.27))]));
    c.spawn((Beacon, PointLight { intensity: 60_000.0, range: 10.0, color: Color::srgb(1.0, 0.85, 0.1), ..default() }, Transform::default(), Visibility::Hidden));
    c.spawn((AudioPlayer::new(a.load("amb.wav")), PlaybackSettings::LOOP));
    c.spawn((Hud, Text::default(), TextFont { font: a.load("f.ttf").into(), ..default() }, Node { position_type: PositionType::Absolute, left: px(40), top: px(12), ..default() }));
    c.spawn((Bar, BackgroundColor(Color::srgb(1.0, 0.23, 0.28)), Node { position_type: PositionType::Absolute, bottom: px(0), height: px(6), width: percent(0), ..default() }));
}

/// Costruisce le collisioni quando tutte le mesh della mappa sono caricate.
fn load(mut g: ResMut<Game>, mut col: ResMut<world::Col>, all: Query<(&Mesh3d, &GlobalTransform), With<ChildOf>>, names: Query<&Name>, ids: Query<Entity, With<Mesh3d>>, meshes: Res<Assets<Mesh>>, mut wait: Local<(usize, u32)>) {
    if g.ready { return }
    let count = ids.iter().filter(|e| names.contains(*e)).count();
    if count == 0 || count != wait.0 { *wait = (count, 0); return }
    wait.1 += 1;
    if wait.1 < 30 { return }
    for e in ids.iter().filter(|e| names.contains(*e)) {
        if let Ok((m, t)) = all.get(e) { if let Some(m) = meshes.get(&m.0) { col.add(m, t) } }
    }
    g.ready = true;
    g.dirty = true;
}

/// Metà sinistra: joystick. Metà destra: visuale.
fn input(mut g: ResMut<Game>, touches: Res<Touches>, win: Single<&Window>, time: Res<Time>, col: Res<world::Col>) {
    let mut mv = Vec2::ZERO;
    for t in touches.iter() {
        if t.start_position().x < win.width() * 0.5 {
            mv = (t.distance() / 60.0).clamp_length_max(1.0);
        } else {
            let d = t.delta();
            g.yaw -= d.x * 0.006;
            g.pitch = (g.pitch - d.y * 0.004).clamp(-1.2, 1.2);
        }
    }
    if !g.walk || !g.ready { return }
    let q = Quat::from_rotation_y(g.yaw);
    let d = q * vec3(mv.x, 0.0, mv.y) * 4.0 * time.delta_secs().min(0.05);
    for part in [vec3(d.x, 0.0, 0.0), vec3(0.0, 0.0, d.z)] {
        if let Some(p) = col.step(g.pos, part) { g.pos = p }
    }
}

fn play(mut c: Commands, mut g: ResMut<Game>, time: Res<Time>, col: Res<world::Col>, a: Res<AssetServer>,
    mut cam: Single<&mut Transform, With<Player>>,
    mut foe: Single<(&mut Transform, &mut Visibility), (With<Foe>, Without<Player>, Without<Beacon>)>,
    mut beacon: Single<(&mut Transform, &mut Visibility), (With<Beacon>, Without<Player>, Without<Foe>)>,
    picks: Query<(&Interaction, &Pick), Changed<Interaction>>,
    mut torch: Single<&mut SpotLight, With<Torch>>, mut bar: Single<&mut Node, With<Bar>>) {
    if !g.ready { return }
    let dt = time.delta_secs().min(0.05);
    let n = &S[g.n];
    for (i, p) in &picks {
        if *i == Interaction::Pressed {
            c.spawn((AudioPlayer::new(a.load("scelta.wav")), PlaybackSettings::DESPAWN));
            g.go(p.0);
            return;
        }
    }
    if g.plan {
        g.plan = false;
        let (x, y, z) = n.goal.unwrap();
        g.path = col.path(g.pos, b(x, y, z));
        // mai bloccare il giocatore: se non c’è percorso, teletrasporta alla meta
        if g.path.is_empty() { g.pos = b(x, y, z); g.walk = false; g.dirty = true }
    }
    if g.walk {
        let (x, y, z) = n.goal.unwrap();
        // avanza il percorso fino al punto più vicino al giocatore
        if let Some(i) = g.path.iter().take(40).enumerate().filter(|(_, p)| p.distance(g.pos) < 2.0).map(|(i, _)| i).last() { g.path.drain(..i); }
        if g.pos.distance(b(x, y, z)) < 2.0 { g.walk = false; g.t = 0.0; g.dirty = true }
        if n.foe > 0.0 {
            // il mostro segue le tue orme (mai attraverso i muri) e si ferma se lo guardi
            if g.trail.last().is_none_or(|p| p.distance(g.pos) > 0.4) { let p = g.pos; g.trail.push(p) }
            g.t += dt;
            let to = g.foe - g.pos;
            let seen = to.length() < 18.0 && to.normalize_or_zero().dot(Quat::from_rotation_y(g.yaw) * Vec3::NEG_Z) > 0.8;
            if g.t > 4.0 && !seen {
                if let Some(&next) = g.trail.first() {
                    g.foe = g.foe.move_towards(next, n.foe * dt);
                    if g.foe.distance(next) < 0.05 { g.trail.remove(0); }
                }
                if g.foe.distance(g.pos) < 0.8 { c.spawn((AudioPlayer::new(a.load("urlo.wav")), PlaybackSettings::DESPAWN)); g.go("preso"); return }
            }
        }
    } else if n.t > 0.0 {
        g.t += dt;
        if g.t >= n.t { g.go(n.x); return }
    }
    bar.width = percent(if !g.walk && n.t > 0.0 { 100.0 * (1.0 - g.t / n.t) } else { 0.0 });
    g.beat -= dt;
    if g.beat <= 0.0 { g.beat = if n.foe > 0.0 { 0.55 } else { 1.0 }; c.spawn((AudioPlayer::new(a.load("cuore.wav")), PlaybackSettings::DESPAWN)); }
    cam.translation = g.pos + Vec3::Y * 1.65;
    cam.rotation = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.0);
    torch.intensity = if time.elapsed_secs().sin() * (time.elapsed_secs() * 7.3).sin() > 0.93 { 150_000.0 } else { 900_000.0 };
    foe.0.translation = g.foe + Vec3::Y * 0.9;
    let look = vec3(g.pos.x, foe.0.translation.y, g.pos.z);
    foe.0.look_at(look, Vec3::Y);
    *foe.1 = if g.walk && n.foe > 0.0 && g.t > 4.0 { Visibility::Visible } else { Visibility::Hidden };
    if let Some(p) = g.path.get(16).or(g.path.last()) { beacon.0.translation = *p + Vec3::Y * 1.5 }
    *beacon.1 = if g.walk { Visibility::Visible } else { Visibility::Hidden };
}

fn ui(mut c: Commands, mut g: ResMut<Game>, a: Res<AssetServer>, old: Query<Entity, With<Panel>>, mut hud: Single<&mut Text, With<Hud>>) {
    let n = &S[g.n];
    hud.0 = if !g.ready { "Caricamento della galleria…".into() }
        else if g.walk { format!("{}  Segui la luce gialla. Sinistra: cammina, destra: guarda.{}", n.ora, if n.foe > 0.0 { "\nVòltati per fermare ciò che ti segue." } else { "" }) }
        else { format!("{}{}", n.ora, if g.mask { "  · maschera" } else { "" }) };
    if !g.ready || !g.dirty { return }
    g.dirty = false;
    for e in &old { c.entity(e).despawn() }
    if g.walk { return }
    let font = || TextFont { font: a.load("f.ttf").into(), ..default() };
    if !n.end.is_empty() && n.id != "ok" { c.spawn((AudioPlayer::new(a.load("urlo.wav")), PlaybackSettings::DESPAWN)); }
    else if n.msg.iter().any(|m| m.contains(':')) { c.spawn((AudioPlayer::new(a.load("radio.wav")), PlaybackSettings::DESPAWN)); }
    let mut text = n.msg.join("\n");
    if !n.end.is_empty() { text = format!("{text}\n\n{}", n.end.to_uppercase()) }
    let mask = g.mask;
    let choices: Vec<_> = if n.end.is_empty() { n.ch.iter().filter(|ch| mask || ch.0 != "Indossa la maschera").copied().collect() } else { vec![("Ricomincia", "a")] };
    c.spawn((Panel, Node { position_type: PositionType::Absolute, right: px(30), bottom: px(20), width: percent(46), flex_direction: FlexDirection::Column, row_gap: px(8), ..default() })).with_children(|p| {
        p.spawn((Text::new(text), font(), Node { padding: UiRect::all(px(10)), ..default() }, BackgroundColor(Color::srgba(0.02, 0.03, 0.03, 0.82))));
        for (i, (label, to)) in choices.into_iter().enumerate() {
            let col = [Color::srgb(0.18, 0.42, 1.0), Color::srgb(0.85, 0.45, 0.08), Color::srgb(0.48, 0.25, 0.82)][i % 3];
            p.spawn((Interaction::None, Pick(to), Node { padding: UiRect::all(px(12)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(col), children![(Text::new(label), font())]));
        }
    });
}
