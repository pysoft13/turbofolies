mod audio;
mod candy;
mod ut;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::miniquad::{Comparison, FilterMode, MipmapFilterMode, TextureWrap, UniformDesc, UniformType};
use macroquad::models::Vertex;
use macroquad::prelude::*;
use macroquad::rand::gen_range as rnd;
use std::f32::consts::{PI, TAU};
use ut::window_conf;

const N: usize = 300;
const END: f32 = 3.0 * N as f32;

fn rgb(c: u32) -> Color { Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255) }
fn dim(c: Color, k: f32) -> Color { Color::new(c.r * k, c.g * k, c.b * k, c.a) }
fn mix(a: Color, b: Color, k: f32) -> Color { Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1.0) }
fn tex(w: u16, h: u16, f: impl Fn(f32, f32) -> Color) -> Texture2D {
    let mut i = Image::gen_image_color(w, h, WHITE);
    for y in 0..h { for x in 0..w { i.set_pixel(x as u32, y as u32, f(x as f32 / w as f32, y as f32 / h as f32)); } }
    let t = Texture2D::from_image(&i);
    let id = t.raw_miniquad_id();
    let gl = unsafe { get_internal_gl() };
    gl.quad_context.texture_generate_mipmaps(id);
    gl.quad_context.texture_set_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    gl.quad_context.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    t
}
fn mesh(t: &Texture2D) -> Mesh { Mesh { vertices: vec![], indices: vec![], texture: Some(t.clone()) } }
/// Textures de carrosserie procedurale (detail albedo, teinte via vertex color)
fn kart_bodies() -> [Texture2D; 4] {
    // Hash 2D cheap pour grain / poussiere
    let n2 = |x: f32, y: f32| {
        let s = (x * 127.1 + y * 311.7).sin() * 43758.5453;
        s - s.floor()
    };
    let wood = tex(256, 256, |x, y| {
        // Cerneaux / anneaux de croissance
        let r = ((x - 0.42).powi(2) * 1.4 + (y - 0.5).powi(2)).sqrt();
        let rings = ((r * 28.0).sin() * 0.5 + 0.5) * 0.35;
        let grain = ((x * 55.0 + (y * 14.0).sin() * 2.5).sin() * 0.5 + 0.5) * 0.3;
        let fine = ((x * 120.0).sin() * (y * 40.0).sin() * 0.5 + 0.5) * 0.12;
        let knot = {
            let d = ((x - 0.28) * 10.0).powi(2) + ((y - 0.62) * 14.0).powi(2);
            (1.0 - d.min(1.0)) * 0.4
        };
        let scratch = if n2(x * 40.0, y * 8.0) > 0.97 { 0.15 } else { 0.0 };
        let dirt = n2(x * 8.0, y * 8.0) * 0.12;
        let v = (0.42 + rings + grain + fine - knot - scratch - dirt).clamp(0.18, 0.95);
        Color::new(v * 1.08, v * 0.82, v * 0.52, 1.0)
    });
    let metal = tex(256, 256, |x, y| {
        let brush = ((y * 140.0 + x * 3.0).sin() * 0.5 + 0.5) * 0.18 + 0.62;
        let brush2 = ((y * 60.0 - x * 5.0).sin() * 0.5 + 0.5) * 0.08;
        // Rivets grille
        let gx = (x * 10.0).fract() - 0.5;
        let gy = (y * 8.0).fract() - 0.5;
        let rivet = if gx * gx + gy * gy < 0.012 { 1.25 } else if gx * gx + gy * gy < 0.02 { 0.7 } else { 1.0 };
        // Joints de panneaux
        let seam = if (x * 5.0).fract() < 0.035 || (y * 4.0).fract() < 0.03 { 0.68 } else { 1.0 };
        // Micro rayures
        let scratch = if n2(x * 50.0, y * 3.0) > 0.98 { 1.2 } else { 1.0 };
        let dirt = 1.0 - n2(x * 5.0, y * 8.0) * 0.16;
        let v = ((brush + brush2) * rivet * seam * scratch * dirt).clamp(0.28, 1.0);
        Color::new(v * 0.82, v * 0.88, v * 0.95, 1.0)
    });
    let rocket = tex(256, 256, |x, y| {
        // Tuiles thermiques
        let tx = (x * 14.0).floor();
        let ty = (y * 12.0).floor();
        let tile = 0.7 + n2(tx, ty) * 0.25;
        let grout = if (x * 14.0).fract() < 0.08 || (y * 12.0).fract() < 0.08 { 0.55 } else { 1.0 };
        // Bandes warning
        let warn = if y > 0.72 && y < 0.82 {
            if ((x * 10.0).floor() as i32) % 2 == 0 { 1.15 } else { 0.55 }
        } else { 1.0 };
        // Traces de chaleur
        let heat = ((x - 0.5).powi(2) * 2.0 + (y - 0.15).powi(2)).sqrt();
        let heat_c = (1.0 - heat * 0.85).max(0.0) * 0.2;
        // Vis / boulons
        let bx = (x * 7.0).fract() - 0.5;
        let by = (y * 6.0).fract() - 0.5;
        let bolt = if bx * bx + by * by < 0.01 { 1.3 } else { 1.0 };
        let v = (tile * grout * warn * bolt + heat_c).clamp(0.25, 1.0);
        Color::new(v * 1.0, v * 0.9 - heat_c * 0.3, v * 0.82 - heat_c * 0.5, 1.0)
    });
    let carbon = tex(256, 256, |x, y| {
        // Tissage 2x2
        let wx = (x * 48.0).sin().abs();
        let wy = (y * 48.0).cos().abs();
        let weave = (wx * wy) * 0.45 + 0.5;
        let weave2 = (((x + y) * 48.0).sin().abs() * ((x - y) * 48.0).cos().abs()) * 0.2;
        // Stries eclair / racing
        let streak = if (x * 1.5 + y * 7.0).fract() < 0.06 { 1.35 }
            else if (x * 1.5 + y * 7.0 + 0.5).fract() < 0.03 { 0.7 }
            else { 1.0 };
        // Micro noise
        let grain = n2(x * 80.0, y * 80.0) * 0.1 + 0.95;
        let v = ((weave + weave2) * streak * grain).clamp(0.22, 1.0);
        Color::new(v * 0.72, v * 0.68, v * 0.95, 1.0)
    });
    [wood, metal, rocket, carbon]
}
#[allow(dead_code)]
fn apply_body_uvs(m: &mut Mesh) {
    for v in &mut m.vertices {
        let p = v.position;
        // Echelle un peu plus fine pour lire le detail 256
        let u = (p.x * 0.28 + p.z * 0.18 + 0.5).rem_euclid(1.0);
        let vv = (p.y * 0.4 + p.z * 0.08 + 0.12).rem_euclid(1.0);
        v.uv = vec2(u, vv);
    }
}

fn quad(m: &mut Mesh, p: [Vec3; 4], c: Color) {
    let n = m.vertices.len() as u16;
    for (p, uv) in p.into_iter().zip([vec2(0., 1.), vec2(1., 1.), vec2(1., 0.), vec2(0., 0.)]) { m.vertices.push(Vertex::new2(p, uv, c)); }
    m.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    let nn = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
    for v in &mut m.vertices[n as usize..] { v.normal = nn.extend(0.); }
}
// Volume effilé, de l'arrière (z0, demi-largeur w0, hauteur h0) vers l'avant (z1, w1, h1)
fn hull(m: &mut Mesh, [z0, z1, w0, w1, y, h0, h1, x]: [f32; 8], c: Color) {
    let v = |s: f32, top: bool, f: bool| {
        let (z, w, h) = if f { (z1, w1, h1) } else { (z0, w0, h0) };
        vec3(x + s * w, if top { h } else { y }, z)
    };
    quad(m, [v(-1., true, false), v(1., true, false), v(1., true, true), v(-1., true, true)], c);
    for (s, k) in [(-1., 0.62), (1., 0.8)] { quad(m, [v(s, false, false), v(s, false, true), v(s, true, true), v(s, true, false)], dim(c, k)); }
    for (f, k) in [(false, 0.5), (true, 0.9)] { quad(m, [v(-1., false, f), v(1., false, f), v(1., true, f), v(-1., true, f)], dim(c, k)); }
}
#[allow(dead_code)]
fn loft(m: &mut Mesh, x: f32, st: &[[f32; 4]], c: Color) {
    let at = |j: usize, i: usize| {
        let [z, w, b, t] = st[j];
        let (sn, cs) = (i as f32 / 16. * TAU).sin_cos();
        let e = |v: f32| v.abs().powf(0.65).copysign(v);
        (vec3(x + w * e(cs), (b + t + (t - b) * e(sn)) / 2., z), vec3(cs / w.max(0.05), sn / ((t - b) / 2.).max(0.05), 0.).normalize(), vec2(i as f32 / 16., j as f32 / (st.len() - 1) as f32))
    };
    for j in 0..st.len() - 1 { for i in 0..16 {
        let v = [at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)];
        quad(m, v.map(|v| v.0), c);
        let k = m.vertices.len() - 4;
        for (q, v) in m.vertices[k..].iter_mut().zip(v) { q.normal = v.1.extend(0.); q.uv = v.2; }
    }}
}
fn ball(m: &mut Mesh, o: Vec3, r: Vec3, col: Color) {
    let (nu, nv) = if r.max_element() > 0.3 { (14, 9) } else { (7, 5) };
    let at = |i: usize, j: usize| {
        let (a, b) = (i as f32 / nu as f32 * TAU, j as f32 / nv as f32 * PI - PI / 2.);
        let n = vec3(b.cos() * a.cos(), b.sin(), b.cos() * a.sin());
        (o + n * r, (n / r).normalize())
    };
    for j in 0..nv { for i in 0..nu {
        let v = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
        quad(m, v.map(|v| v.0), col);
        let k = m.vertices.len() - 4;
        for (q, v) in m.vertices[k..].iter_mut().zip(v) { q.normal = v.1.extend(0.); }
    }}
}
fn eyes(m: &mut Mesh, p: Vec3, r: f32) {
    for x in [-r * 1.3, r * 1.3] {
        ball(m, p + vec3(x, 0., 0.), Vec3::splat(r), WHITE);
        ball(m, p + vec3(x, 0., r * 0.8), Vec3::splat(r * 0.45), BLACK);
    }
}
#[allow(dead_code)]
fn eye(m: &mut Mesh, p: Vec3, r: f32, iris: Color) {
    ball(m, p, Vec3::splat(r), WHITE);
    ball(m, p + vec3(0., 0., r * 0.72), Vec3::splat(r * 0.56), iris);
    ball(m, p + vec3(0., 0., r * 1.08), Vec3::splat(r * 0.3), BLACK);
    ball(m, p + vec3(r * 0.2, r * 0.22, r * 1.3), Vec3::splat(r * 0.13), WHITE);
}
// phares, faisceau et feux arrière pour la nuit
fn headlights(t: &Texture2D) -> Mesh {
    let mut m = mesh(t);
    // Phares avant + feux arriere
    for (x, z, col) in [(-0.55, 1.95, 0xfff6c0), (0.55, 1.95, 0xfff6c0), (-0.7, -1.7, 0xff1515), (0.7, -1.7, 0xff1515)] {
        ball(&mut m, vec3(x, 0.85, z), Vec3::splat(0.19), rgb(col));
    }
    for v in &mut m.vertices { v.normal.w = 3.; }
    let k = m.vertices.len();
    // Faisceau long (plus visible)
    quad(&mut m, [vec3(-1.2, 0.06, 1.2), vec3(1.2, 0.06, 1.2), vec3(4.5, 0.06, 22.), vec3(-4.5, 0.06, 22.)], Color::new(1., 0.96, 0.75, 0.55));
    // Tache de lumiere au sol (plus large, plus proche)
    quad(&mut m, [vec3(-3.5, 0.04, 2.0), vec3(3.5, 0.04, 2.0), vec3(6.0, 0.04, 14.), vec3(-6.0, 0.04, 14.)], Color::new(1., 0.94, 0.65, 0.28));
    for v in &mut m.vertices[k..] { v.normal.w = -2.; }
    m
}
#[allow(dead_code)]
fn gift(t: &Texture2D) -> Mesh {
    let mut m = mesh(t);
    hull(&mut m, [-0.85, 0.85, 0.85, 0.85, -0.85, 0.85, 0.85, 0.], rgb(0x9ff4ff));
    for v in &mut m.vertices { v.normal.w = 2.; }
    m
}
#[allow(dead_code)]
fn banana(t: &Texture2D) -> Mesh {
    let mut m = mesh(t);
    let p = |k: usize| { let a = k as f32 * 0.4 - 1.2; vec3(a.sin() * 1.3, 0.35 + (1. - a.cos()) * 1.1, 0.) };
    let r = |k: usize| 0.4 - 0.035 * (k as f32 - 3.).powi(2);
    for k in 0..4 { tube(&mut m, p(k), p(k + 1), r(k), r(k + 1), rgb(0xffe135)); }
    tube(&mut m, p(6), p(6) + vec3(0.15, 0.25, 0.), 0.09, 0.07, rgb(0x5a3a10));
    m
}
#[allow(dead_code)]
fn bomb(t: &Texture2D) -> Mesh {
    let mut m = mesh(t);
    ball(&mut m, vec3(0., 0.9, 0.), Vec3::splat(0.8), rgb(0x222230));
    tube(&mut m, vec3(0., 1.6, 0.), vec3(0.3, 2.1, 0.), 0.16, 0.08, rgb(0xaaaaaa));
    ball(&mut m, vec3(0.33, 2.2, 0.), Vec3::splat(0.22), rgb(0xffb020));
    eyes(&mut m, vec3(0., 1.05, 0.7), 0.17);
    m
}
fn mascot(t: &Texture2D) -> [Mesh; 2] {
    let mut m = mesh(t);
    let mut r = mesh(t);
    let (gold, dark) = (rgb(0xffc21f), rgb(0x22242e));
    ball(&mut m, Vec3::ZERO, Vec3::splat(1.05), gold);
    eyes(&mut m, vec3(0., 0.25, 0.9), 0.24);
    path(&mut m, &[vec3(-0.35, -0.3, 0.97), vec3(0., -0.48, 1.0), vec3(0.35, -0.3, 0.97)], 0.07, dark);
    tube(&mut m, vec3(0., 0.95, 0.), vec3(0., 1.5, 0.), 0.1, 0.1, dark);
    hull(&mut m, [-0.35, 0.35, 1.75, 1.75, -0.7, 0.7, 0.7, -3.1], dark);
    for y in [-0.45, 0.45] { path(&mut m, &[vec3(-0.9, y * 0.5, 0.3), vec3(-1.45, y, 0.1)], 0.14, gold); }
    hull(&mut r, [-0.16, 0.16, 1.4, 1.4, 1.5, 1.58, 1.58, 0.], rgb(0xe8202c));
    ball(&mut r, vec3(0., 1.56, 0.), Vec3::splat(0.2), dark);
    [m, r]
}
fn stamp(m: &Mesh, at: Mat4) {
    unsafe { get_internal_gl().quad_gl.push_model_matrix(at); }
    draw_mesh(m);
    unsafe { get_internal_gl().quad_gl.pop_model_matrix(); }
}
fn split(m: Mesh) -> Vec<Mesh> {
    m.vertices.chunks(2800).map(|v| Mesh { vertices: v.to_vec(), indices: (0..v.len() as u16 / 4).flat_map(|q| [0u16, 1, 2, 0, 2, 3].map(|k| q * 4 + k)).collect(), texture: m.texture.clone() }).collect()
}
fn tube(m: &mut Mesh, a: Vec3, b: Vec3, r0: f32, r1: f32, col: Color) {
    let d = (b - a).normalize();
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    for i in 0..10 {
        let n = |k: usize| { let t = k as f32 * TAU / 10.; u * t.cos() + v * t.sin() };
        let (p, q) = (n(i), n(i + 1));
        quad(m, [a + p * r0, a + q * r0, b + q * r1, b + p * r1], col);
        let k = m.vertices.len() - 4;
        for (vx, nn) in m.vertices[k..].iter_mut().zip([p, q, q, p]) { vx.normal = nn.extend(0.); }
    }
}
fn path(m: &mut Mesh, pts: &[Vec3], r: f32, col: Color) {
    for w in pts.windows(2) { tube(m, w[0], w[1], r, r, col); ball(m, w[1], Vec3::splat(r), col); }
}
fn tri(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, col: Color) { quad(m, [a, b, c, c], col); }
fn spectator(m: &mut Mesh, at: Vec3, size: f32, who: usize, mirror: bool, along: f32) {
    let k = m.vertices.len();
    quad(m, [at; 4], WHITE);
    let (mut a, mut b) = ((who % 8) as f32 / 8. + 0.002, (who % 8 + 1) as f32 / 8. - 0.002);
    if mirror { std::mem::swap(&mut a, &mut b); }
    let corners = [(-0.5, 0., a, 0.249), (0.5, 0., b, 0.249), (0.5, 1., b, 0.001), (-0.5, 1., a, 0.001)];
    for (v, (x, y, u, t)) in m.vertices[k..].iter_mut().zip(corners) { v.uv = vec2(u, t); v.normal = vec4(x * size, y * size, along, -6.); }
}
// segments de piste bordés de gradins (côté extérieur)
fn stands(i: usize) -> bool { i < 16 || i > N - 16 || (96..112).contains(&i) || (196..212).contains(&i) }
fn near_stands(i: usize) -> bool { (i + N - 2..=i + N + 2).any(|k| stands(k % N)) }
fn card(t: &Texture2D, w: f32) -> Mesh {
    let mut m = mesh(t);
    quad(&mut m, [vec3(-w / 2., 0., 0.), vec3(w / 2., 0., 0.), vec3(w / 2., w, 0.), vec3(-w / 2., w, 0.)], WHITE);
    for v in &mut m.vertices { v.normal.w = 3.; }
    m
}
// Pilotes sculptés hors ligne : surface lisse et texture peinte avec ombres dans les creux
const DRIVERS: [(&[u8], &[u8]); 8] = [(include_bytes!("../assets/d0h.bin"), include_bytes!("../assets/td0.png")), (include_bytes!("../assets/d1h.bin"), include_bytes!("../assets/td1.png")), (include_bytes!("../assets/d2h.bin"), include_bytes!("../assets/td2.png")), (include_bytes!("../assets/d3h.bin"), include_bytes!("../assets/td3.png")), (include_bytes!("../assets/d4h.bin"), include_bytes!("../assets/td4.png")), (include_bytes!("../assets/d5h.bin"), include_bytes!("../assets/td5.png")), (include_bytes!("../assets/d6h.bin"), include_bytes!("../assets/td6.png")), (include_bytes!("../assets/d7h.bin"), include_bytes!("../assets/td7.png"))];
fn sculpted(data: &[u8], tex: &Texture2D) -> Vec<Mesh> {
    let word = |i: usize| [data[i], data[i + 1], data[i + 2], data[i + 3]];
    let real = |i: usize| f32::from_le_bytes(word(i));
    let (mut i, mut out) = (0, vec![]);
    while i < data.len() {
        let (nv, ni) = (u32::from_le_bytes(word(i)) as usize, u32::from_le_bytes(word(i + 4)) as usize);
        i += 8;
        let mut m = mesh(tex);
        for _ in 0..nv {
            let mut v = Vertex::new2(vec3(real(i), real(i + 4), real(i + 8)), vec2(real(i + 32), real(i + 36)), WHITE);
            v.color = word(i + 24);
            v.normal = vec4(real(i + 12), real(i + 16), real(i + 20), real(i + 28));
            m.vertices.push(v);
            i += 40;
        }
        m.indices = data[i..i + ni * 2].chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        i += ni * 2;
        out.push(m);
    }
    out
}
const KARTS: [(&[u8], &[u8]); 4] = [(include_bytes!("../assets/k0h.bin"), include_bytes!("../assets/tk0.png")), (include_bytes!("../assets/k1h.bin"), include_bytes!("../assets/tk1.png")), (include_bytes!("../assets/k2h.bin"), include_bytes!("../assets/tk2.png")), (include_bytes!("../assets/k3h.bin"), include_bytes!("../assets/tk3.png"))];
const WHEELS: [(&[u8], &[u8]); 4] = [(include_bytes!("../assets/w0h.bin"), include_bytes!("../assets/tw0.png")), (include_bytes!("../assets/w1h.bin"), include_bytes!("../assets/tw1.png")), (include_bytes!("../assets/w2h.bin"), include_bytes!("../assets/tw2.png")), (include_bytes!("../assets/w3h.bin"), include_bytes!("../assets/tw3.png"))];
const KARTS_FAR: [&[u8]; 4] = [include_bytes!("../assets/kl0h.bin"), include_bytes!("../assets/kl1h.bin"), include_bytes!("../assets/kl2h.bin"), include_bytes!("../assets/kl3h.bin")];
const WHEELS_FAR: [&[u8]; 4] = [include_bytes!("../assets/wl0h.bin"), include_bytes!("../assets/wl1h.bin"), include_bytes!("../assets/wl2h.bin"), include_bytes!("../assets/wl3h.bin")];
const DRIVERS_FAR: [&[u8]; 8] = [include_bytes!("../assets/dl0h.bin"), include_bytes!("../assets/dl1h.bin"), include_bytes!("../assets/dl2h.bin"), include_bytes!("../assets/dl3h.bin"), include_bytes!("../assets/dl4h.bin"), include_bytes!("../assets/dl5h.bin"), include_bytes!("../assets/dl6h.bin"), include_bytes!("../assets/dl7h.bin")];
// Chaque texture n'est décodée qu'une fois
fn cached(png: &'static [u8]) -> Texture2D {
    thread_local! { static SEEN: std::cell::RefCell<Vec<(*const u8, Texture2D)>> = Default::default(); }
    SEEN.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(t) = s.iter().find(|t| t.0 == png.as_ptr()) { return t.1.clone(); }
        let t = load(png);
        s.push((png.as_ptr(), t.clone()));
        t
    })
}
// Ombre, 4 emplacements de roues (avant, arrière, avant, arrière), puis carrosserie et pilote
fn car(kart: usize, pilot: usize, _: &[Texture2D], white: &Texture2D, near: bool) -> Vec<Mesh> {
    let pid = pilot % 8;
    let plain = tex(2, 2, |_, _| WHITE);
    let mut sh = mesh(white);
    quad(&mut sh, [vec3(-2.6, 0.03, -2.8), vec3(2.6, 0.03, -2.8), vec3(2.6, 0.03, 2.8), vec3(-2.6, 0.03, 2.8)], Color::new(0., 0., 0., 1.));
    for v in &mut sh.vertices { v.normal = vec4(0., 1., 0., -1.); }
    
    let (body, wheel, driver) = if near {
        (sculpted(KARTS[kart].0, &cached(KARTS[kart].1)), sculpted(WHEELS[kart].0, &cached(WHEELS[kart].1)), sculpted(DRIVERS[pid].0, &cached(DRIVERS[pid].1)))
    } else {
        (sculpted(KARTS_FAR[kart], &plain), sculpted(WHEELS_FAR[kart], &plain), sculpted(DRIVERS_FAR[pid], &plain))
    };
    // la roue modèle a un rayon de 1 et une demi-largeur de 0,36
    let sized = |n: usize, r: f32, hw: f32| {
        let mut w = mesh(&plain);
        if let Some(src) = wheel.get(n) {
            w.texture = src.texture.clone();
            w.indices = src.indices.clone();
            w.vertices = src.vertices.iter().map(|v| { let mut v = v.clone(); v.position *= vec3(hw / 0.36, r, r); v }).collect();
        }
        w
    };
    let mut out = vec![sh, sized(0, 0.68, 0.48), sized(0, 0.85, 0.62), sized(1, 0.68, 0.48), sized(1, 0.85, 0.62)];
    out.extend(body);
    out.extend(driver);
    out
}

fn flat(rot: f32, w: f32, h: f32) {
    if rot == 0. { set_default_camera(); } else { set_camera(&Camera2D { rotation: 90., zoom: vec2(-2. / h, -2. / w) * rot, target: vec2(w, h) / 2., ..Default::default() }); }
}
fn cone(m: &mut Mesh, o: Vec3, [r0, r1, y0, y1]: [f32; 4], n: usize, c: Color) {
    for i in 0..n {
        let p = |i: usize, r: f32, y: f32| { let a = (i as f32 + 0.5) / n as f32 * TAU; o + vec3(a.cos() * r, y, a.sin() * r) };
        quad(m, [p(i, r0, y0), p(i + 1, r0, y0), p(i + 1, r1, y1), p(i, r1, y1)], c);
    }
}
fn draw_car(m: &[Mesh], at: Mat4, spin: f32, steer: f32, lift: f32, speed: f32) {
    let put = |t: Mat4, m: &Mesh| {
        unsafe { get_internal_gl().quad_gl.push_model_matrix(t); }
        draw_mesh(m);
        unsafe { get_internal_gl().quad_gl.pop_model_matrix(); }
    };
    // --- Ombres dynamiques (blob multi-couches, projetees au sol) ---
    let light_xz = vec3(-0.45, 0., -0.32);
    let h_fade = (1.0 - (lift * 0.4).min(0.88)).max(0.15);
    let stretch = 1.0 + (speed / 80.).clamp(0., 1.0);
    let skew = (speed / 100.).clamp(0., 0.45);
    // Plus le kart saute, plus l'ombre se decale dans le sens de la lumiere
    let ox = light_xz.x * (1.4 + lift * 1.3);
    let oz = light_xz.z * (1.4 + lift * 1.3) - skew * 1.6;
    // 3 couches : contact, milieu, large douce
    for (i, (sc, yoff, _dark)) in [(1.55f32, 0.015, 0.7), (1.15, 0.025, 0.85), (0.8, 0.04, 1.0)].into_iter().enumerate() {
        let sx = sc * stretch * h_fade;
        let sz = sc * (0.9 + stretch * 0.25) * h_fade;
        let k = 0.6 + i as f32 * 0.28;
        let shadow = Mat4::from_translation(vec3(ox * k, yoff - lift, oz * k))
            * at
            * Mat4::from_scale(vec3(sx, 1., sz));
        put(shadow, &m[0]);
    }
    for part in &m[5..] { put(at, part); }
    for (k, r, z, turn) in [(1, 0.68, 1.25, steer), (2, 0.85, -1.2, 0.)] {
        for x in [-1.48, 1.48] {
            put(at * Mat4::from_translation(vec3(x, r, z)) * Mat4::from_rotation_y(turn) * Mat4::from_rotation_x(spin), &m[k]);
            put(at * Mat4::from_translation(vec3(x, r, z)) * Mat4::from_rotation_y(turn) * Mat4::from_rotation_x(spin), &m[k + 2]);
        }
    }
}
// Shaders optimisés Adreno 615 (Pixel 3a) : mediump, moins de pow/normalize/branches
const VERT: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
varying vec2 uv; varying lowp vec4 color; varying mediump vec3 n; varying mediump vec3 p; varying mediump float g; varying mediump float d;
uniform mat4 Model; uniform mat4 Projection; uniform float rot;
uniform mediump vec3 eye; uniform highp float time;
void main() {
  vec4 w = Model * vec4(position, 1.0);
  uv = texcoord;
  if (normal.w < -5.0) {
    // spectateur : panneau tourne vers la camera, pose (ligne de l atlas) et saut animes
    vec2 to = eye.xz - w.xz;
    float dist = max(length(to), 0.001);
    float h = fract(sin(dot(w.xz, vec2(12.9898, 78.233))) * 43758.5453);
    float h2 = fract(h * 17.31);
    // ola qui parcourt les gradins par moments
    float ola = clamp((sin(time * 2.4 - normal.z * 0.24) - 0.8) * 5.0, 0.0, 1.0) * step(0.0, sin(time * 0.4));
    float beat = sin(time * (5.0 + 5.0 * h2) + h * 6.2831);
    float pose = 0.0;
    float hop = 0.0;
    if (ola > 0.15) { pose = 1.0; hop = ola * 0.6; }
    else if (dist < 42.0 && h < 0.65) { pose = 1.0; hop = abs(beat) * 0.35; }
    else if (h < 0.3) { pose = step(0.2, beat); hop = max(beat - 0.2, 0.0) * 0.35; }
    else if (h < 0.55) { pose = 1.0 + step(0.0, beat); }
    else if (h < 0.75) { pose = 3.0; hop = abs(beat) * 0.07; }
    else { pose = step(0.9, sin(time * 0.9 + h * 40.0)); }
    float sway = sin(time * (2.0 + 2.0 * h2) + h * 20.0) * 0.09 * normal.y;
    w.xz += vec2(to.y, -to.x) / dist * (normal.x + sway);
    w.y += normal.y + hop;
    uv.y += pose * 0.25;
  }
  gl_Position = Projection * w;
  p = w.xyz;
  n = (Model * vec4(normal.xyz, 0.0)).xyz;
  g = normal.w;
  color = color0 * 0.0039215686;
  d = gl_Position.w;
  if (rot != 0.0) gl_Position.xy = vec2(-gl_Position.y, gl_Position.x) * rot;
}";
const FRAG: &str = "#version 100
precision mediump float;
varying highp vec2 uv; varying lowp vec4 color; varying mediump vec3 n; varying mediump vec3 p; varying mediump float g; varying mediump float d;
uniform sampler2D Texture; uniform vec3 eye; uniform vec3 fog;
uniform highp float time;
void main() {
  if (g < -5.0) {
    lowp vec4 s = color * texture2D(Texture, uv);
    if (s.a < 0.5) discard;
    lowp float dark = 1.0 - step(dot(fog, vec3(0.333)), 0.12) * 0.3;
    gl_FragColor = vec4(mix(s.rgb * dark, fog, clamp((d - 90.0) * 0.0022, 0.0, 1.0)), 1.0);
    return;
  }
  if (g < -3.5) {
    vec3 a1 = texture2D(Texture, uv + vec2(time * 0.018, time * 0.011)).rgb;
    vec3 a2 = texture2D(Texture, uv * 1.9 - vec2(time * 0.022, -time * 0.007)).rgb;
    vec3 sea = color.rgb * (a1 + a2) * 0.6 + vec3(1.0, 0.97, 0.85) * max(a1.r + a2.r - 1.1, 0.0) * 1.3;
    vec3 look = normalize(eye - p);
    sea = mix(sea, vec3(0.75, 0.9, 1.0), 0.4 * pow(1.0 - max(look.y, 0.0), 4.0));
    gl_FragColor = vec4(mix(sea, fog, clamp((d - 150.0) / 900.0, 0.0, 0.65)), color.a);
    return;
  }
  // --- early outs (ombres / soft / unlit) ---
  if (g < -1.5) {
    float a = 1.0 - clamp(length((uv - 0.5) * 2.5), 0.0, 1.0);
    gl_FragColor = vec4(color.rgb, color.a * a * a);
    return;
  }
  if (g < -0.5) {
    vec2 q = (uv - 0.5) * 2.0;
    float a = 1.0 - clamp(length(q * vec2(1.05, 0.9)), 0.0, 1.0);
    a = a * a * (3.0 - 2.0 * a); // smoothstep
    gl_FragColor = vec4(0.0, 0.0, 0.0, a * 0.62);
    return;
  }
  lowp vec4 t = color * texture2D(Texture, uv);
  if (t.a < 0.5) discard;
  // Route / unlit
  if (g > 2.5) {
    gl_FragColor = vec4(mix(t.rgb, fog, clamp((d - 90.0) * 0.0022, 0.0, 1.0)), t.a);
    return;
  }
  // --- eclairage carrosserie optimise Adreno ---
  mediump vec3 N = normalize(n);
  mediump vec3 V = eye - p;
  // normalize approx : rsqrt via inversesqrt not in ES1.00 → normalize OK
  V = normalize(V);
  mediump float ndv = max(dot(N, V), 0.0);
  if (ndv < 0.0) { N = -N; ndv = -ndv; }
  // Lumiere fixe (pas de uniform supplementaire)
  const mediump vec3 L = vec3(0.32, 0.88, 0.25);
  mediump float ndl = max(dot(N, L), 0.0);
  // Ambient hemispherique cheap
  mediump float hemi = N.y * 0.5 + 0.5;
  lowp vec3 amb = mix(vec3(0.36, 0.33, 0.31), vec3(0.55, 0.60, 0.72), hemi);
  lowp vec3 c = t.rgb * (amb + vec3(0.52, 0.48, 0.40) * ndl);

  // Speculaire carrosserie uniquement si gloss
  if (g > 0.05) {
    // Blinn sans normalize(H) : H ≈ L+V deja proche unit si L et V unit
    mediump vec3 H = L + V;
    mediump float ndh = max(dot(N, H) * inversesqrt(max(dot(H, H), 1e-4)), 0.0);
    // puissance ~16 via multiplies
    mediump float spec = ndh * ndh;
    spec = spec * spec;
    spec = spec * spec;
    mediump float gloss = min(g, 1.2);
    // Spec serre + rim teinte albedo (pas de lavage blanc)
    mediump float fres = (1.0 - ndv);
    fres = fres * fres;
    c += vec3(spec * 0.4 * gloss);
    c += t.rgb * (fres * 0.12 * gloss);
  }

  // Nuit cheap
  mediump float night = step(dot(fog, vec3(0.333)), 0.12);
  c *= 1.0 - night * 0.55;
  c += t.rgb * night * 0.55 * clamp(1.0 - d * 0.015, 0.0, 1.0);
  if (p.y < -0.78) {
    mediump float wave = sin(p.x * 0.9 + time * 1.6) + sin(p.z * 0.8 - time * 1.3) + sin((p.x + p.z) * 0.5 + time);
    c = c * vec3(0.6, 0.88, 1.0) + vec3(0.25, 0.4, 0.4) * pow(max(wave / 3.0, 0.0), 3.0);
  }
  c = clamp(c, 0.0, 1.0);
  // Fog
  mediump float fogk = clamp((d - 80.0) * 0.0022, 0.0, 1.0);
  lowp float alpha = (g > 1.9 && g < 2.3) ? 0.45 : t.a;
  if (p.y < -0.78 && eye.y < -0.72) { gl_FragColor = vec4(mix(c, vec3(0.02, 0.3, 0.45), clamp((d - 16.0) / 120.0, 0.0, 0.92)), alpha); return; }
  gl_FragColor = vec4(mix(c, fog, fogk), alpha);
}";

fn material(fog: Color) -> Material {
    let m = load_material(
        ShaderSource::Glsl { vertex: VERT, fragment: FRAG },
        MaterialParams {
            pipeline_params: PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))), ..Default::default() },
            uniforms: vec![UniformDesc::new("eye", UniformType::Float3), UniformDesc::new("fog", UniformType::Float3), UniformDesc::new("rot", UniformType::Float1), UniformDesc::new("time", UniformType::Float1)],
            ..Default::default()
        },
    ).expect("shader");
    m.set_uniform("fog", vec3(fog.r, fog.g, fog.b));
    m
}
// Texture PNG avec mipmaps et répétition
fn load(bytes: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(bytes, None);
    let id = t.raw_miniquad_id();
    let gl = unsafe { get_internal_gl() };
    gl.quad_context.texture_generate_mipmaps(id);
    gl.quad_context.texture_set_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    gl.quad_context.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    t
}

struct World { p: Vec<Vec3>, meshes: Vec<Mesh>, mat: Material, sky: Texture2D, zones: Vec<(f32, f32, usize)>, water: Vec<Mesh>, fish: Vec<Mesh>, bubble: Vec<Mesh>, back: Vec<Mesh> }
impl World {
    fn tan(&self, i: usize) -> Vec3 { (self.p[(i + 1) % N] - self.p[(i + N - 1) % N]).normalize() }
    fn edge(&self, i: usize, x: f32, y: f32) -> Vec3 {
        let t = self.tan(i % N);
        self.p[i % N] + vec3(-t.z, 0., t.x) * x + vec3(0., y, 0.)
    }
    // position, avant, droite, longueur du segment, courbure (positive = virage à droite)
    fn frame(&self, u: f32) -> (Vec3, Vec3, Vec3, f32, f32) {
        let i = (u.floor() as i32).rem_euclid(N as i32) as usize;
        let k = u - u.floor();
        let (a, b) = (self.p[i], self.p[(i + 1) % N]);
        let (t0, t1) = (self.tan(i), self.tan((i + 1) % N));
        let f = t0.lerp(t1, k).normalize();
        let len = a.distance(b);
        (a.lerp(b, k), f, vec3(-f.z, 0., f.x), len, t1.dot(vec3(-t0.z, 0., t0.x)) / len)
    }
    fn new(n: usize) -> Self {
        // ciel, horizon, sol, relief
        let [_top, fog, soil, _hill] = [
            [0xc7307f, 0xffc4da, 0xff9ec4, 0xffb3d9], // 0: Prairie Bonbon / pays des sucreries
            [0x00a8e8, 0xfff0b0, 0xffd873, 0x0096be],
            [0x0a0430, 0x4a1a7a, 0x3a1a82, 0x10132a], [0x3a7bd5, 0xe8f4ff, 0xf4f8ff, 0x8aa8c8], [0x2a0a10, 0xa0381a, 0x5a302a, 0x2a1418], [0x3a8ee6, 0xffe6b0, 0xf0c070, 0xbe8246], [0x050a25, 0x1e4682, 0x182848, 0x0c142d], [0x008ce6, 0xc8f0ff, 0x1a90d0, 0x1e6e5a], [0x02030e, 0x0c0e1e, 0x30323e, 0x090a18],
            [0x0a0520, 0x1a0a40, 0x000010, 0x050510], // 9: Rainbow Road
        ][n].map(rgb);
        let (a, k, b, m): (f32, f32, f32, f32) = [(0.18, 3., 0.0, 1.), (0.14, 4., 0.09, 2.), (0.1, 5., 0.13, 3.), (0.22, 2., 0.1, 5.), (0.12, 3., 0.15, 4.), (0.16, 3., 0.12, 5.), (0.2, 2., 0.11, 6.), (0.13, 4., 0.12, 2.), (0.15, 4., 0.1, 3.), (0.17, 3., 0.14, 4.)][n];
        let p = (0..N).map(|i| {
            let t = i as f32 / N as f32 * TAU;
            let r = 260. * (1. + a * (k * t).sin() + b * (m * t).cos());
            // Rainbow Road: banking doux (piste inclinee, kart reste droit)
            let bank = if n == 9 { (t * 4.0).sin() * 0.15 } else { 0.0 };
            vec3(r * t.cos() * 1.25, bank * 8.0, r * t.sin())
        }).collect();
        let sky = if n == 9 {
            // Ciel spatial procedural (etoiles + Terre)
            tex(256, 128, |u, v| {
                let stars = if ((u * 97.3 + v * 53.7).sin() * 1000.0).fract() > 0.992 { 1.0 } else { 0.0 };
                let earth = if (u - 0.15).powi(2) * 4.0 + (v - 0.4).powi(2) < 0.08 { 0.3 } else { 0.0 };
                let base = 0.02 + v * 0.03;
                Color::new(base + stars * 0.9 + earth * 0.2, base + stars * 0.85 + earth * 0.4, base + stars * 1.0 + earth * 0.8, 1.0)
            })
        } else {
            load([&include_bytes!("../assets/sky0.png")[..], &include_bytes!("../assets/sky1.png")[..], &include_bytes!("../assets/sky2.png")[..], &include_bytes!("../assets/sky3.png")[..], &include_bytes!("../assets/sky4.png")[..], &include_bytes!("../assets/sky5.png")[..], &include_bytes!("../assets/sky6.png")[..], &include_bytes!("../assets/sky7.png")[..], &include_bytes!("../assets/sky8.png")[..]][n])
        };
        let white = tex(2, 2, |_, _| WHITE);
        let [_road_png, grass, ads, fans, garage] = [load(include_bytes!("../assets/road.png")), load(include_bytes!("../assets/grass.png")), load(include_bytes!("../assets/ads.png")), load(include_bytes!("../assets/fans.png")), load(include_bytes!("../assets/garage.png"))];
        let [sand, fence, _tree] = [load(include_bytes!("../assets/gravel.png")), load(include_bytes!("../assets/fence.png")), load(include_bytes!("../assets/tree.png"))];
        let planks = load(include_bytes!("../assets/planks.png"));
        // --- Textures de piste thématiques (procédurales, tileables) ---
                let n2 = |u: f32, v: f32| { let s = (u * 127.1 + v * 311.7).sin() * 43758.5453; s - s.floor() };
        let road_asphalt = tex(128, 128, |u, v| {
            let nse = ((u * 17. + v * 13.).sin() * 0.5 + (u * 29. - v * 11.).sin() * 0.3).abs();
            let grit = n2(u * 40., v * 40.) * 0.1;
            let crack = if n2(u * 8., v * 3.) > 0.92 && (v * 60.).fract() < 0.15 { 0.2 } else { 0. };
            let base = 0.52 + nse * 0.1 + grit - crack;
            let line = if (u - 0.5).abs() < 0.03 && ((v * 10.) as i32 % 2 == 0) { 0.95 } else { 0. };
            let edge = if u < 0.06 || u > 0.94 { 0.8 } else { 0. };
            let tire = if (u - 0.32).abs() < 0.04 || (u - 0.68).abs() < 0.04 { 0.08 * n2(u * 20., v * 5.) } else { 0. };
            let g = (base + line * 0.45 + edge * 0.2 - tire).clamp(0.2, 1.);
            Color::new(g, g, g * 0.96, 1.)
        });
        let road_sand = tex(128, 128, |u, v| {
            let nse = ((u * 23. + v * 19.).sin() * 0.5 + (u * 41.).cos() * 0.3 + (v * 37.).sin() * 0.2).abs();
            let grit = n2(u * 30., v * 30.) * 0.12;
            let r = 0.82 + nse * 0.1 + grit;
            let g = 0.68 + nse * 0.08 + grit * 0.5;
            let b = 0.42 + nse * 0.06;
            let rut = if (u - 0.35).abs() < 0.05 || (u - 0.65).abs() < 0.05 { 0.12 } else { 0. };
            Color::new((r - rut).min(1.), (g - rut).min(1.), (b - rut * 0.5).min(1.), 1.)
        });
        let road_snow = tex(128, 128, |u, v| {
            let nse = ((u * 19. + v * 23.).sin() * 0.4 + (u * 47.).cos() * 0.2).abs();
            let spark = if n2(u * 50., v * 50.) > 0.94 { 0.25 } else { 0. };
            let track = if (u - 0.4).abs() < 0.06 || (u - 0.6).abs() < 0.06 { 0.1 * n2(u * 10., v * 8.) } else { 0. };
            let g = (0.88 + nse * 0.08 + spark - track).min(1.);
            Color::new(g, g, g * 1.02, 1.)
        });
        let road_lava = tex(128, 128, |u, v| {
            let nse = ((u * 11. + v * 7.).sin() * 0.5 + (u * 3. + v * 13.).cos() * 0.4).abs();
            let crack = ((u * 8.).sin() * (v * 6.).cos()).abs();
            let glow = (1.0 - crack).powf(2.0) * 0.5;
            let r = 0.35 + nse * 0.2 + glow * 0.6;
            let g = 0.12 + nse * 0.08 + glow * 0.25;
            let b = 0.05 + glow * 0.05;
            Color::new(r.min(1.), g.min(1.), b.min(1.), 1.)
        });
        let road_neon = tex(128, 128, |u, v| {
            let base = 0.12 + n2(u * 20., v * 20.) * 0.05;
            let grid = if (u * 8.).fract() < 0.06 || (v * 8.).fract() < 0.06 { 0.55 } else { 0. };
            let line = if (u - 0.5).abs() < 0.025 { 0.9 } else { 0. };
            Color::new(base + grid * 0.3 + line * 0.2, base + grid * 0.8 + line * 0.9, base + grid * 0.9 + line, 1.)
        });
        let road_night = tex(128, 128, |u, v| {
            let nse = ((u * 15. + v * 11.).sin() * 0.5).abs();
            let g = 0.28 + nse * 0.1 + n2(u * 25., v * 25.) * 0.08;
            let line = if (u - 0.5).abs() < 0.03 && ((v * 8.) as i32 % 2 == 0) { 0.7 } else { 0. };
            Color::new(g + line * 0.5, g + line * 0.5, g * 0.9 + line * 0.2, 1.)
        });
        let road_coral = tex(128, 128, |u, v| {
            let nse = ((u * 13. + v * 17.).sin() * 0.5 + (u * 31.).cos() * 0.3).abs();
            let pebble = if n2(u * 18., v * 18.) > 0.85 { 0.15 } else { 0. };
            Color::new(0.75 + nse * 0.1 + pebble, 0.55 + nse * 0.08, 0.48 + nse * 0.06, 1.)
        });
        let road = match n {
            0 => load(include_bytes!("../assets/choco.png")),
            1 => road_coral,
            2 => road_neon.clone(),
            3 => road_snow,
            4 => road_lava,
            5 => road_sand,
            6 => road_neon,
            7 => planks.clone(),
            8 => road_night,
            9 => {
                // Rainbow Road damier (style Mario Kart)
                let rainbow = tex(64, 64, |u, v| {
                    let cell_u = (u * 8.0).floor() as i32;
                    let cell_v = (v * 8.0).floor() as i32;
                    let checker = (cell_u + cell_v) % 2 == 0;
                    let hue = ((cell_u as f32 * 0.15 + cell_v as f32 * 0.1).fract() + 1.0).fract();
                    let (r, g, b) = if hue < 0.16 { (1.0, hue * 6.25, 0.0) }
                        else if hue < 0.33 { (1.0 - (hue - 0.16) * 6.0, 1.0, 0.0) }
                        else if hue < 0.5 { (0.0, 1.0, (hue - 0.33) * 6.0) }
                        else if hue < 0.66 { (0.0, 1.0 - (hue - 0.5) * 6.0, 1.0) }
                        else if hue < 0.83 { ((hue - 0.66) * 6.0, 0.0, 1.0) }
                        else { (1.0, 0.0, 1.0 - (hue - 0.83) * 6.0) };
                    let mul = if checker { 1.15 } else { 0.75 };
                    Color::new(r * mul, g * mul, b * mul, 1.0)
                });
                rainbow
            },
            _ => road_asphalt,
        };
        // --- Textures pour Ville de Nuit (immeubles + commerces) ---
        let _night_facade = if n == 8 {
            tex(128, 256, |u, v| {
                let floor = (v * 8.0).floor() as i32;
                let window = if (u * 4.0).fract() > 0.15 && (u * 4.0).fract() < 0.85 && (v * 8.0).fract() > 0.25 && (v * 8.0).fract() < 0.75 {
                    if (floor + (u * 4.0).floor() as i32) % 3 != 0 { Color::new(1.0, 0.95, 0.7, 1.0) } else { Color::new(0.15, 0.2, 0.35, 1.0) }
                } else { Color::new(0.25, 0.22, 0.2, 1.0) };
                window
            })
        } else { white.clone() };
        let shop_front = if n == 8 {
            tex(128, 64, |u, v| {
                if v > 0.65 { Color::new(0.9, 0.15, 0.2, 1.0) } // enseigne rouge
                else if v > 0.55 { Color::new(0.95, 0.9, 0.6, 1.0) } // bandeau
                else if u > 0.1 && u < 0.9 && v > 0.15 && v < 0.5 { Color::new(0.3, 0.45, 0.7, 1.0) } // vitrine
                else { Color::new(0.35, 0.3, 0.28, 1.0) }
            })
        } else { white.clone() };
        let _neon_sign = if n == 8 {
            tex(64, 32, |u, v| {
                let on = (u * 8.0).fract() < 0.7 && (v * 4.0).fract() < 0.8;
                if on { Color::new(1.0, 0.2, 0.4, 1.0) } else { Color::new(0.1, 0.05, 0.1, 1.0) }
            })
        } else { white.clone() };
        // Texture pyramides désert (grains + joints de blocs)
        let pyramid_tex = if n == 5 {
            tex(128, 128, |u, v| {
                let grain = ((u * 40. + v * 30.).sin() * 0.5 + 0.5) * 0.15;
                let block = if (u * 6.).fract() < 0.04 || (v * 8.).fract() < 0.04 { 0.12 } else { 0.0 };
                let base = 0.78 + grain - block;
                Color::new(base * 0.95, base * 0.78, base * 0.45, 1.0)
            })
        } else { white.clone() };
        // Texture feuilles pour arbres corail
        let leaf_tex = if n == 1 {
            tex(64, 64, |u, v| {
                let vein = if (u * 8.).fract() < 0.08 || (v * 6.).fract() < 0.06 { 0.15 } else { 0.0 };
                let g = 0.25 + (u * v).sin().abs() * 0.2 - vein;
                Color::new(0.15, g, 0.2, 1.0)
            })
        } else { white.clone() };
        // Texture aiguilles / neige pour sapins (Pic Glacé et autres)
        let needle_tex = tex(64, 64, |u, v| {
            let needle = if (u * 12.).fract() < 0.15 { 0.2 } else { 0.0 };
            let snow = if v > 0.7 { 0.4 } else { 0.0 };
            let g = 0.18 + needle - snow * 0.1;
            Color::new(0.7 + snow, 0.75 + snow, 0.8 + snow, 1.0)
        });
        // Texture bateau
        let boat_tex = if n == 1 {
            tex(64, 32, |u, v| {
                if v > 0.6 { Color::new(0.9, 0.9, 0.95, 1.0) } // voile
                else if u < 0.15 || u > 0.85 { Color::new(0.4, 0.25, 0.15, 1.0) } // coque
                else { Color::new(0.2, 0.5, 0.8, 1.0) } // eau
            })
        } else { white.clone() };
        // Repeat + filtrage pour textures procedurales
        {
            let id = road.raw_miniquad_id();
            let gl = unsafe { get_internal_gl() };
            gl.quad_context.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
            gl.quad_context.texture_set_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
        }
        // Accotements : planches sur le ponton, asphalte en ville de nuit, sable ailleurs
        let verge = match n { 0 => load(include_bytes!("../assets/cream.png")), 7 => planks.clone(), 8 => road.clone(), _ => sand.clone() };
        let _curb = tex(4, 16, |_, v| if (v * 8.) as usize % 2 == 0 { rgb(0xe8202c) } else { rgb(0xf8f6f0) });
        let check = tex(64, 8, |u, v| if ((u * 16.) as i32 + (v * 2.) as i32) % 2 == 0 { WHITE } else { BLACK });
        let prop = tex(64, 64, |u, v| if (u * 64.) as i32 % 16 < 9 && (v * 64.) as i32 % 8 < 4 { rgb(0xffd870) } else { rgb(0x2a2e4a) });
        let mut w = World { p, meshes: vec![], mat: material(fog), sky, back: vec![], water: vec![], fish: vec![], bubble: vec![], zones: vec![(80., 0., 0), (175., -3., 0), (245., 3., 0), (30., 3., 1), (150., -3., 1), (225., 0., 1)] };
        if n == 1 {
            for i in 0..N { w.p[i].y = dive(i as f32); }
            w.zones.retain(|z| z.0 < 100. || z.0 > 192.);
        }
        if n == 7 { w.zones.extend([(45., -3., 2), (112., 2., 2), (190., 3., 2), (285., -2., 2)]); }
        if n != 9 { // Rainbow Road : pas de plan de sol (espace)
            if n == 1 {
            seaside(&mut w);
        } else if n == 0 {
            candy::land(&mut w);
        } else {
            let mut g = mesh(&grass);
            for x in -12..12 { for z in -12..12 {
                let (x, z) = (x as f32 * 60., z as f32 * 60.);
                quad(&mut g, [vec3(x, -0.15, z), vec3(x + 60., -0.15, z), vec3(x + 60., -0.15, z + 60.), vec3(x, -0.15, z + 60.)], soil);
            }}
            for v in &mut g.vertices { v.uv *= 5.; if n == 7 { v.normal.w = 0.75; } }
            w.meshes.push(g);
        }
        }
        // Prairie Bonbon : muret en gaufrette, sans grillage pour dégager la vue
        let wall = if n == 0 { load(include_bytes!("../assets/wafer.png")) } else { ads.clone() };
        let mut extra_meshes: Vec<Mesh> = vec![];
        for chunk in 0..10 {
            let (mut r, mut c, mut d, mut t, mut s) = (mesh(&road), mesh(&white), mesh(&wall), mesh(if n == 2 || n == 6 || n == 8 { &prop } else { &white }), mesh(&fans));
            let (mut o, mut q) = (mesh(&white), mesh(&garage));
            let (mut gv, mut fe) = (mesh(&verge), mesh(&fence));
            for i in chunk * 30..chunk * 30 + 30 {
                let j = i + 1;
                let stand = stands(i);
                let strip = |m: &mut Mesh, x0: f32, x1: f32, y: f32| quad(m, [w.edge(i, x0, y), w.edge(i, x1, y), w.edge(j, x1, y), w.edge(j, x0, y)], WHITE);
                // Piste élargie (±9.5) + UV tileable le long du circuit
                {
                    let k = r.vertices.len();
                    strip(&mut r, -9.5, 9.5, 0.);
                    // u = largeur piste, v = progression sur le circuit
                    let v0 = i as f32 * 0.4;
                    let v1 = (i + 1) as f32 * 0.4;
                    if r.vertices.len() >= k + 4 {
                        r.vertices[k].uv = vec2(0., v0);
                        r.vertices[k + 1].uv = vec2(1., v0);
                        r.vertices[k + 2].uv = vec2(1., v1);
                        r.vertices[k + 3].uv = vec2(0., v1);
                        // Rainbow Road: piste emissive
                        if n == 9 {
                            for v in &mut r.vertices[k..k+4] { v.normal.w = 3.0; }
                        }
                    }
                }
                // Lignes lumineuses (neon / futuriste / nuit)
                if n == 2 || n == 6 || n == 8 {
                    let glow = if n == 6 { rgb(0x00e5ff) } else if n == 2 { rgb(0xe040fb) } else { rgb(0xff1744) };
                    let glow2 = if n == 6 { rgb(0xff00e5) } else if n == 2 { rgb(0x00e5ff) } else { rgb(0xffea00) };
                    let k0 = o.vertices.len();
                    strip(&mut o, -0.15, 0.15, 0.04);
                    strip(&mut o, -9.3, -8.85, 0.03);
                    strip(&mut o, 8.85, 9.3, 0.03);
                    for v in &mut o.vertices[k0..] { v.color = glow.into(); v.normal.w = 3.; }
                    if i % 5 == 0 {
                        let k1 = o.vertices.len();
                        let a = w.edge(i, -9.0, 0.025).lerp(w.edge(j, -9.0, 0.025), 0.42);
                        let b = w.edge(i, 9.0, 0.025).lerp(w.edge(j, 9.0, 0.025), 0.42);
                        let c2 = w.edge(i, 9.0, 0.025).lerp(w.edge(j, 9.0, 0.025), 0.58);
                        let d = w.edge(i, -9.0, 0.025).lerp(w.edge(j, -9.0, 0.025), 0.58);
                        quad(&mut o, [a, b, c2, d], glow2);
                        for v in &mut o.vertices[k1..] { v.normal.w = 3.; }
                    }
                }
                // Kerbs 3D rouge/blanc en relief (hauteur ~0.28)
                let kerb_h = 0.28;
                let red = rgb(0xe8202c);
                let white_k = rgb(0xf8f6f0);
                for side in [-1.0f32, 1.0].into_iter().filter(|_| n != 0) {
                    let (x_in, x_out) = if side < 0. { (-11.0, -9.5) } else { (9.5, 11.0) };
                    let col_a = if (i / 2) % 2 == 0 { red } else { white_k };
                    let col_b = if (i / 2) % 2 == 0 { white_k } else { red };
                    // Faces latérales (relief)
                    quad(&mut c, [w.edge(i, x_in, 0.), w.edge(j, x_in, 0.), w.edge(j, x_in, kerb_h), w.edge(i, x_in, kerb_h)], dim(col_a, 0.7));
                    quad(&mut c, [w.edge(i, x_out, 0.), w.edge(i, x_out, kerb_h), w.edge(j, x_out, kerb_h), w.edge(j, x_out, 0.)], dim(col_a, 0.5));
                    // Dessus en damier rouge/blanc (deux moitiés de segment)
                    for (f0, f1, cc) in [(0.0f32, 0.5, col_a), (0.5, 1.0, col_b)] {
                        let qa = w.edge(i, x_in, kerb_h).lerp(w.edge(j, x_in, kerb_h), f0);
                        let qb = w.edge(i, x_out, kerb_h).lerp(w.edge(j, x_out, kerb_h), f0);
                        let qc = w.edge(i, x_out, kerb_h).lerp(w.edge(j, x_out, kerb_h), f1);
                        let qd = w.edge(i, x_in, kerb_h).lerp(w.edge(j, x_in, kerb_h), f1);
                        quad(&mut c, [qa, qb, qc, qd], cc);
                    }
                    // Biseau supérieur intérieur pour un rendu plus réaliste
                    let bevel = 0.06;
                    quad(&mut c, [
                        w.edge(i, x_in, kerb_h),
                        w.edge(j, x_in, kerb_h),
                        w.edge(j, x_in - side * 0.12, kerb_h - bevel),
                        w.edge(i, x_in - side * 0.12, kerb_h - bevel),
                    ], dim(col_a, 0.85));
                }
                strip(&mut gv, -15.5, -11.0, 0.01);
                strip(&mut gv, 11.0, 15.5, 0.01);
                // === CITE FUTURISTE style Neo Bowser City ===
                if n == 6 {
                    let cyan = rgb(0x00e5ff);
                    let mag = rgb(0xff00e5);
                    let pink = rgb(0xff2fd0);
                    let metal = rgb(0x37474f);
                    let dark = rgb(0x1a237e);
                    let yel = rgb(0xffea00);
                    // Murs lateraux hauts type tunnel tech
                    for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                        let x0 = side * 12.0;
                        let x1 = side * 16.5;
                        // Panneau mural principal
                        quad(&mut o, [
                            w.edge(i, x0, 0.), w.edge(j, x0, 0.),
                            w.edge(j, x0, 7.5), w.edge(i, x0, 7.5)
                        ], dark);
                        // Cadre metal
                        tube(&mut o, w.edge(i, x0, 0.), w.edge(i, x0, 7.5), 0.12, 0.12, metal);
                        tube(&mut o, w.edge(j, x0, 0.), w.edge(j, x0, 7.5), 0.12, 0.12, metal);
                        // Bandes neon verticales
                        let nx = side * 12.15;
                        let neon_col = if (i + (side > 0.) as usize) % 2 == 0 { cyan } else { mag };
                        let kn = o.vertices.len();
                        quad(&mut o, [
                            w.edge(i, nx, 0.3), w.edge(j, nx, 0.3),
                            w.edge(j, nx, 7.2), w.edge(i, nx, 7.2)
                        ], neon_col);
                        for v in &mut o.vertices[kn..] { v.normal.w = 3.; }
                        // Hexagones / losanges lumineux sur le mur
                        if i % 5 == 0 {
                            for row in 0..3 {
                                let y = 1.2 + row as f32 * 2.0;
                                let cx = side * 12.05;
                                let _mid_i = i as f32 + 0.5;
                                let cpos = w.edge(i, cx, y).lerp(w.edge(j, cx, y), 0.5);
                                let tdir = (w.edge(j, cx, y) - w.edge(i, cx, y)).normalize_or_zero();
                                let up = vec3(0., 1., 0.);
                                let s = 0.55;
                                let hex_col = if row % 2 == 0 { cyan } else { pink };
                                let kh = o.vertices.len();
                                // losange
                                quad(&mut o, [
                                    cpos + up * s,
                                    cpos + tdir * s * 0.7,
                                    cpos - up * s,
                                    cpos - tdir * s * 0.7,
                                ], hex_col);
                                for v in &mut o.vertices[kh..] { v.normal.w = 3.; }
                            }
                        }
                        // Tuyaux tech horizontaux
                        for y in [2.0f32, 4.5, 6.8] {
                            let pc = if (y as i32) % 3 == 0 { cyan } else { mag };
                            tube(&mut o, w.edge(i, side * 12.4, y), w.edge(j, side * 12.4, y), 0.1, 0.1, pc);
                        }
                        // Structure arriere plus profonde
                        quad(&mut o, [
                            w.edge(i, x1, 0.), w.edge(j, x1, 0.),
                            w.edge(j, x1, 9.0), w.edge(i, x1, 9.0)
                        ], dim(dark, 0.7));
                    }
                    // Arche / portique au-dessus de la piste (tous les 4 segments)
                    if i % 5 == 0 {
                        let arch_col = if (i / 4) % 2 == 0 { cyan } else { pink };
                        // Piliers
                        for side in [-1.0f32, 1.0] {
                            tube(&mut o, w.edge(i, side * 10.8, 0.), w.edge(i, side * 10.8, 9.5), 0.22, 0.22, metal);
                            tube(&mut o, w.edge(i, side * 10.8, 0.), w.edge(i, side * 10.8, 9.5), 0.12, 0.12, arch_col);
                        }
                        // Traverse superieure
                        tube(&mut o, w.edge(i, -11.5, 9.5), w.edge(i, 11.5, 9.5), 0.28, 0.28, metal);
                        let kt = o.vertices.len();
                        tube(&mut o, w.edge(i, -11.5, 9.7), w.edge(i, 11.5, 9.7), 0.1, 0.1, arch_col);
                        for v in &mut o.vertices[kt..] { v.normal.w = 3.; }
                        // Panneau central type enseigne
                        let ksign = o.vertices.len();
                        quad(&mut o, [
                            w.edge(i, -4.0, 8.2), w.edge(i, 4.0, 8.2),
                            w.edge(i, 4.0, 10.5), w.edge(i, -4.0, 10.5)
                        ], rgb(0x0a192f));
                        // Contour neon
                        tube(&mut o, w.edge(i, -4.0, 8.2), w.edge(i, 4.0, 8.2), 0.08, 0.08, arch_col);
                        tube(&mut o, w.edge(i, -4.0, 10.5), w.edge(i, 4.0, 10.5), 0.08, 0.08, arch_col);
                        tube(&mut o, w.edge(i, -4.0, 8.2), w.edge(i, -4.0, 10.5), 0.08, 0.08, arch_col);
                        tube(&mut o, w.edge(i, 4.0, 8.2), w.edge(i, 4.0, 10.5), 0.08, 0.08, arch_col);
                        for v in &mut o.vertices[ksign..] { v.normal.w = 3.; }
                        // Petits triangles deco
                        for s in [-1.0f32, 1.0] {
                            let ktr = o.vertices.len();
                            tri(&mut o,
                                w.edge(i, s * 5.5, 9.0),
                                w.edge(i, s * 7.5, 8.5),
                                w.edge(i, s * 7.5, 9.5),
                                yel);
                            for v in &mut o.vertices[ktr..] { v.normal.w = 3.; }
                        }
                    }
                    // Plafond partiel / poutres transversales
                    if i % 4 == 1 {
                        for x in [-6.0f32, 0.0, 6.0] {
                            tube(&mut o, w.edge(i, x - 0.8, 11.0), w.edge(j, x + 0.8, 11.0), 0.15, 0.15, metal);
                        }
                        // Neon plafond
                        let kp = o.vertices.len();
                        tube(&mut o, w.edge(i, -8.0, 10.5), w.edge(j, 8.0, 10.5), 0.08, 0.08, cyan);
                        for v in &mut o.vertices[kp..] { v.normal.w = 3.; }
                    }
                    // Modules lateraux type cabines / hangars
                    if i % 5 == 2 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * 14.0, 0.);
                            let h = 5.5;
                            let wbox = 2.2;
                            // Boite
                            quad(&mut o, [base + vec3(-wbox, 0., -wbox), base + vec3(wbox, 0., -wbox), base + vec3(wbox, h, -wbox), base + vec3(-wbox, h, -wbox)], metal);
                            quad(&mut o, [base + vec3(-wbox, 0., wbox), base + vec3(-wbox, h, wbox), base + vec3(wbox, h, wbox), base + vec3(wbox, 0., wbox)], dim(metal, 0.8));
                            quad(&mut o, [base + vec3(-wbox, h, -wbox), base + vec3(wbox, h, -wbox), base + vec3(wbox, h, wbox), base + vec3(-wbox, h, wbox)], dim(metal, 0.6));
                            // Fenetre neon
                            let kf = o.vertices.len();
                            quad(&mut o, [
                                base + vec3(-1.2, 1.5, -wbox - 0.05),
                                base + vec3(1.2, 1.5, -wbox - 0.05),
                                base + vec3(1.2, 4.0, -wbox - 0.05),
                                base + vec3(-1.2, 4.0, -wbox - 0.05),
                            ], cyan);
                            for v in &mut o.vertices[kf..] { v.normal.w = 3.; }
                            // Antenne
                            tube(&mut o, base + vec3(0., h, 0.), base + vec3(0., h + 2.0, 0.), 0.08, 0.05, metal);
                            ball(&mut o, base + vec3(0., h + 2.1, 0.), Vec3::splat(0.2), mag);
                        }
                    }
                }
                if i % 4 == 0 {
                    let cv = w.frame(i as f32).4;
                    if cv.abs() > 0.009 {
                        let at = w.edge(i, -cv.signum() * 13.5, 0.);
                        for k in 0..3 { let y = k as f32 * 0.5; cone(&mut o, at, [0.9, 0.9, y, y + 0.44], 10, if k == 1 { WHITE } else { rgb(0xd62828) }); }
                    }
                }
                // Décors supplémentaires : piles de pneus et balises
                if i % 5 == 2 && n != 0 {
                    for side in [-1.0f32, 1.0] {
                        let base = w.edge(i, side * 10.5, 0.);
                        for k in 0..3 {
                            let y = 0.25 + k as f32 * 0.45;
                            tube(&mut o, base + vec3(0., y - 0.2, 0.), base + vec3(0., y + 0.2, 0.), 0.55, 0.55, if k % 2 == 0 { rgb(0x222228) } else { rgb(0xe8202c) });
                        }
                    }
                }
                if i % 7 == 3 && n != 0 {
                    for side in [-1.0f32, 1.0] {
                        let p0 = w.edge(i, side * 12.8, 0.);
                        let p1 = w.edge(i, side * 12.8, 2.4);
                        tube(&mut o, p0, p1, 0.08, 0.08, rgb(0x888890));
                        ball(&mut o, p1, Vec3::splat(0.22), if (i / 7) % 2 == 0 { rgb(0xffcc00) } else { rgb(0x22d3ee) });
                    }
                }
                // Panneaux pub / panneaux de signalisation (tous circuits)
                if i % 9 == 1 && n != 0 {
                    for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                        let base = w.edge(i, side * 14.5, 0.);
                        tube(&mut o, base, base + vec3(0., 4.5, 0.), 0.1, 0.1, rgb(0x78909c));
                        let col = [rgb(0xff5252), rgb(0x40c4ff), rgb(0x69f0ae), rgb(0xffd740), rgb(0xe040fb)][(i / 9) % 5];
                        quad(&mut o, [
                            base + vec3(-side * 0.1, 3.2, -1.2),
                            base + vec3(-side * 0.1, 3.2, 1.2),
                            base + vec3(-side * 0.1, 5.2, 1.2),
                            base + vec3(-side * 0.1, 5.2, -1.2),
                        ], col);
                        // Contour
                        tube(&mut o, base + vec3(0., 3.2, -1.2), base + vec3(0., 5.2, -1.2), 0.05, 0.05, WHITE);
                        tube(&mut o, base + vec3(0., 3.2, 1.2), base + vec3(0., 5.2, 1.2), 0.05, 0.05, WHITE);
                    }
                }
                // Decors proches piste (circuits nature)
                if ((n == 1 || n == 3 || n == 4 || n == 5) && i % 4 == 0) || (n == 7 && i % 8 == 0) {
                    for side in [-1.0f32, 1.0] {
                        let base = w.edge(i, side * (12.5 + (i % 3) as f32 * 0.8), 0.);
                        match n {
                            1 => {
                                ball(&mut o, base + vec3(0., 0.25, 0.), vec3(0.5, 0.3, 0.4), rgb(0xbcaaa4));
                                if i % 5 == 0 { ball(&mut o, base + vec3(0.4, 0.15, 0.2), vec3(0.25, 0.12, 0.2), rgb(0xffccbc)); }
                            }
                            3 => {
                                ball(&mut o, base + vec3(0., 0.4, 0.), vec3(0.9, 0.5, 0.7), WHITE);
                                if i % 5 == 0 {
                                    cone(&mut o, base + vec3(side * 0.8, 0., 0.3), [0.5, 0.1, 0., 1.8], 5, rgb(0x1b5e20));
                                    cone(&mut o, base + vec3(side * 0.8, 0., 0.3), [0.25, 0., 1.0, 1.85], 5, WHITE);
                                }
                            }
                            4 => {
                                ball(&mut o, base + vec3(0., 0.35, 0.), vec3(0.7, 0.45, 0.55), rgb(0x3e2723));
                                if i % 4 == 0 { ball(&mut o, base + vec3(0., 0.55, 0.), Vec3::splat(0.18), rgb(0xff6d00)); }
                            }
                            5 => {
                                ball(&mut o, base + vec3(0., 0.3, 0.), vec3(1.0, 0.4, 0.8), rgb(0xe8c87a));
                                ball(&mut o, base + vec3(0.5, 0.2, 0.3), vec3(0.35, 0.2, 0.3), rgb(0xbcaaa4));
                            }
                            _ => {
                                tube(&mut o, base, base + vec3(0., 1.4, 0.), 0.04, 0.03, rgb(0x558b2f));
                                tube(&mut o, base + vec3(0.3, 0., 0.2), base + vec3(0.3, 1.2, 0.2), 0.04, 0.03, rgb(0x689f38));
                                if i % 5 == 0 { ball(&mut o, base + vec3(-side * 0.5, 0.35, 0.), Vec3::splat(0.35), rgb(0xff5252)); }
                            }
                        }
                    }
                }
                // Barriers basses supplementaires
                if i % 5 == 0 && n != 0 {
                    for side in [-1.0f32, 1.0] {
                        let a = w.edge(i, side * 12.2, 0.3);
                        let b2 = w.edge(i + 1, side * 12.2, 0.3);
                        tube(&mut o, a, b2, 0.12, 0.12, if (i / 4) % 2 == 0 { rgb(0xe8202c) } else { WHITE });
                        tube(&mut o, a + vec3(0., 0.35, 0.), b2 + vec3(0., 0.35, 0.), 0.1, 0.1, if (i / 4) % 2 == 0 { WHITE } else { rgb(0xe8202c) });
                    }
                }
                // === VILLES DENSES : Galaxie Neon (2), Cite Futuriste (6), Ville de Nuit (8) ===
                if (n == 2 || n == 6 || n == 8) && i % 2 == 0 {
                    for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                        let dist = 18. + (i % 5) as f32 * 3.5;
                        let at = w.edge(i, side * dist, 0.);
                        if w.p.iter().any(|q| q.distance(at) < 12.) { continue; }
                        let floors = match n {
                            2 => 3 + (i / 2 + side as i32 as usize) % 5,
                            6 => 4 + (i / 2) % 6,
                            _ => 5 + (i / 2) % 8,
                        };
                        let bw = 1.6 + (i % 4) as f32 * 0.45;
                        let (body, neon, win_on, win_off) = match n {
                            2 => (rgb(0x4a148c), rgb(0xe040fb), rgb(0xff80ab), rgb(0x311b92)), // galaxie rose/violet
                            6 => (rgb(0x0d47a1), rgb(0x00e5ff), rgb(0x80d8ff), rgb(0x01579b)), // futur cyan
                            _ => (rgb(0x212121), rgb(0xff1744), rgb(0xfff59d), rgb(0x0d47a1)), // nuit
                        };
                        let fh = if n == 8 { 3.4 } else if n == 6 { 3.1 } else { 2.7 };
                        for f in 0..floors {
                            let y0 = f as f32 * fh;
                            let y1 = y0 + fh - 0.15;
                            let col = if f % 2 == 0 { body } else { dim(body, 0.88) };
                            quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(bw, y0, -bw), at + vec3(bw, y1, -bw), at + vec3(-bw, y1, -bw)], col);
                            quad(&mut t, [at + vec3(-bw, y0, bw), at + vec3(-bw, y1, bw), at + vec3(bw, y1, bw), at + vec3(bw, y0, bw)], dim(col, 0.82));
                            quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(-bw, y1, -bw), at + vec3(-bw, y1, bw), at + vec3(-bw, y0, bw)], dim(col, 0.7));
                            quad(&mut t, [at + vec3(bw, y0, -bw), at + vec3(bw, y0, bw), at + vec3(bw, y1, bw), at + vec3(bw, y1, -bw)], dim(col, 0.92));
                            // Fenetres grille
                            for wx in 0..3 {
                                for wy in 0..2 {
                                    let fx = -bw + 0.35 + wx as f32 * (bw * 1.7 / 3.);
                                    let fy = y0 + 0.4 + wy as f32 * ((fh - 0.5) / 2.);
                                    let lit = if (i + f + wx + wy) % 3 != 0 { win_on } else { win_off };
                                    quad(&mut t, [
                                        at + vec3(fx, fy, -bw - 0.04),
                                        at + vec3(fx + 0.45, fy, -bw - 0.04),
                                        at + vec3(fx + 0.45, fy + 0.7, -bw - 0.04),
                                        at + vec3(fx, fy + 0.7, -bw - 0.04),
                                    ], lit);
                                }
                            }
                            // Bande neon
                            if n != 0 && f % 2 == 0 {
                                quad(&mut t, [
                                    at + vec3(-bw - 0.06, y1 - 0.18, -bw - 0.06),
                                    at + vec3(bw + 0.06, y1 - 0.18, -bw - 0.06),
                                    at + vec3(bw + 0.06, y1, -bw - 0.06),
                                    at + vec3(-bw - 0.06, y1, -bw - 0.06),
                                ], neon);
                            }
                        }
                        let top_y = floors as f32 * fh;
                        // Toit
                        quad(&mut t, [at + vec3(-bw, top_y, -bw), at + vec3(bw, top_y, -bw), at + vec3(bw, top_y, bw), at + vec3(-bw, top_y, bw)], dim(body, 0.6));
                        // Antenne / sommet
                        tube(&mut t, at + vec3(0., top_y, 0.), at + vec3(0., top_y + 2.2 + (i % 3) as f32, 0.), 0.08, 0.04, rgb(0xb0bec5));
                        ball(&mut t, at + vec3(0., top_y + 2.4 + (i % 3) as f32, 0.), Vec3::splat(0.22), neon);
                        // Petit batiment secondaire plus proche
                        if i % 5 == 0 {
                            let at2 = w.edge(i, side * (dist - 5.), 0.);
                            let h2 = 4. + (i % 3) as f32 * 2.;
                            let w2 = 1.3;
                            quad(&mut t, [at2 + vec3(-w2, 0., -w2), at2 + vec3(w2, 0., -w2), at2 + vec3(w2, h2, -w2), at2 + vec3(-w2, h2, -w2)], dim(body, 0.9));
                            quad(&mut t, [at2 + vec3(-w2, 0., w2), at2 + vec3(-w2, h2, w2), at2 + vec3(w2, h2, w2), at2 + vec3(w2, 0., w2)], dim(body, 0.75));
                            quad(&mut t, [at2 + vec3(-w2, 0., -w2), at2 + vec3(-w2, h2, -w2), at2 + vec3(-w2, h2, w2), at2 + vec3(-w2, 0., w2)], dim(body, 0.7));
                            quad(&mut t, [at2 + vec3(w2, 0., -w2), at2 + vec3(w2, 0., w2), at2 + vec3(w2, h2, w2), at2 + vec3(w2, h2, -w2)], dim(body, 0.85));
                            quad(&mut t, [at2 + vec3(-w2, h2, -w2), at2 + vec3(w2, h2, -w2), at2 + vec3(w2, h2, w2), at2 + vec3(-w2, h2, w2)], dim(body, 0.6));
                            // Enseigne neon
                            quad(&mut t, [at2 + vec3(-1.0, h2 * 0.6, -w2 - 0.05), at2 + vec3(1.0, h2 * 0.6, -w2 - 0.05), at2 + vec3(1.0, h2 * 0.8, -w2 - 0.05), at2 + vec3(-1.0, h2 * 0.8, -w2 - 0.05)], neon);
                        }
                    }
                    // Mobilier urbain : lampadaires doubles
                    if i % 4 == 0 {
                        for side in [-1.0f32, 1.0] {
                            let base = w.edge(i, side * 13.0, 0.);
                            tube(&mut o, base, base + vec3(0., 5.5, 0.), 0.1, 0.08, rgb(0x607d8b));
                            tube(&mut o, base + vec3(0., 5.5, 0.), base + vec3(-side * 1.2, 5.2, 0.), 0.06, 0.06, rgb(0x78909c));
                            let lamp = base + vec3(-side * 1.2, 5.1, 0.);
                            ball(&mut o, lamp, Vec3::splat(0.28), if n == 8 { rgb(0xffe082) } else if n == 6 { rgb(0x80d8ff) } else { rgb(0xf8bbd0) });
                            // Glow plane
                            let k = o.vertices.len();
                            quad(&mut o, [
                                lamp + vec3(-1.5, -0.1, -1.5), lamp + vec3(1.5, -0.1, -1.5),
                                lamp + vec3(1.5, -0.1, 1.5), lamp + vec3(-1.5, -0.1, 1.5),
                            ], Color::new(1., 0.9, 0.6, 0.25));
                            for v in &mut o.vertices[k..] { v.normal.w = -2.; }
                        }
                    }
                }
                // === DESERT DE SABLE (5) : pyramides, dunes, rochers ===
                if n == 5 {
                    let sand_c = rgb(0xe8c87a);
                    let sand_d = rgb(0xc4a35a);
                    let stone = rgb(0xbcaaa4);
                    let stone_d = rgb(0x8d6e63);
                    // Pyramides texturées (rares)
                    if i % 18 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * (28. + (i % 5) as f32 * 4.), 0.);
                            let h = 12. + (i % 4) as f32 * 3.;
                            let half = h * 0.55;
                            let apex = base + vec3(0., h, 0.);
                            let c0 = base + vec3(-half, 0., -half);
                            let c1 = base + vec3(half, 0., -half);
                            let c2 = base + vec3(half, 0., half);
                            let c3 = base + vec3(-half, 0., half);
                            let mut pyr = mesh(&pyramid_tex);
                            // 4 faces avec UV
                            let faces = [(apex, c0, c1), (apex, c1, c2), (apex, c2, c3), (apex, c3, c0)];
                            for (a, b, c) in faces {
                                let k = pyr.vertices.len();
                                tri(&mut pyr, a, b, c, WHITE);
                                if pyr.vertices.len() >= k + 4 {
                                    pyr.vertices[k].uv = vec2(0.5, 0.);
                                    pyr.vertices[k+1].uv = vec2(0., 1.);
                                    pyr.vertices[k+2].uv = vec2(1., 1.);
                                    pyr.vertices[k+3].uv = vec2(1., 1.);
                                    for v in &mut pyr.vertices[k..] { v.normal.w = 2.6; }
                                }
                            }
                            w.meshes.push(pyr);
                        }
                    }
                    // Rochers / mesas
                    if i % 4 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * (16. + (i % 4) as f32 * 2.), 0.);
                            let h = 3. + (i % 5) as f32 * 1.2;
                            let r0 = 2.0 + (i % 3) as f32 * 0.5;
                            // Mesa
                            cone(&mut t, base, [r0, r0 * 0.85, 0., h * 0.7], 6, stone);
                            cone(&mut t, base, [r0 * 0.85, r0 * 0.5, h * 0.7, h], 6, stone_d);
                            // Petit rocher
                            ball(&mut t, base + vec3(r0 + 1.5, 0.8, 1.), vec3(1.4, 1.0, 1.2), sand_d);
                        }
                    }
                    // Dunes basses le long de la piste
                    if i % 5 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let a = w.edge(i, side * 13.5, 0.);
                            let b2 = w.edge(j, side * 13.5, 0.);
                            let mid = a.lerp(b2, 0.5) + vec3(0., 1.2, 0.);
                            tri(&mut t, a, b2, mid, sand_c);
                            tri(&mut t, a + vec3(side * 2., 0., 0.), b2 + vec3(side * 2., 0., 0.), mid + vec3(side * 1.5, 0.3, 0.), sand_d);
                        }
                    }
                    // Dunes plus nombreuses et plus hautes
                    if i % 5 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let a = w.edge(i, side * 15.0, 0.);
                            let b2 = w.edge(j, side * 15.0, 0.);
                            let mid = a.lerp(b2, 0.5) + vec3(0., 2.2 + (i % 3) as f32 * 0.4, 0.);
                            tri(&mut t, a, b2, mid, sand_c);
                            tri(&mut t, a + vec3(side * 3.5, 0., 0.), b2 + vec3(side * 3.5, 0., 0.), mid + vec3(side * 2.0, 0.5, 0.), sand_d);
                        }
                    }
                    // Palmiers
                    if i % 4 == 1 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * 14.0, 0.);
                            // Tronc
                            tube(&mut o, base, base + vec3(0., 4.5, 0.), 0.22, 0.16, rgb(0x8d6e63));
                            // Feuillage (plusieurs boules)
                            let top = base + vec3(0., 4.8, 0.);
                            ball(&mut o, top, vec3(1.4, 0.6, 1.4), rgb(0x2e7d32));
                            ball(&mut o, top + vec3(0.8, 0.3, 0.5), vec3(1.0, 0.45, 1.0), rgb(0x388e3c));
                            ball(&mut o, top + vec3(-0.7, 0.2, -0.4), vec3(0.9, 0.4, 0.9), rgb(0x43a047));
                            // Noix de coco
                            if i % 8 == 1 {
                                ball(&mut o, top + vec3(0.3, -0.2, 0.2), Vec3::splat(0.18), rgb(0x5d4037));
                                ball(&mut o, top + vec3(-0.2, -0.15, -0.3), Vec3::splat(0.15), rgb(0x6d4c41));
                            }
                        }
                    }

                    // Os / totems desert
                    if i % 11 == 3 && !(stand && i % 5 == 0) {
                        let base = w.edge(i, if i % 5 == 0 { -15. } else { 15. }, 0.);
                        tube(&mut o, base, base + vec3(0., 4.5, 0.), 0.2, 0.15, stone);
                        ball(&mut o, base + vec3(0., 5.0, 0.), vec3(0.8, 0.5, 0.6), WHITE);
                        tube(&mut o, base + vec3(-0.9, 5.0, 0.), base + vec3(0.9, 5.0, 0.), 0.12, 0.12, WHITE);
                    }
                    // Cactus
                    if i % 6 == 2 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * 14.5, 0.);
                            let green = rgb(0x6b8e3a);
                            tube(&mut t, base, base + vec3(0., 3.2, 0.), 0.25, 0.22, green);
                            tube(&mut t, base + vec3(0., 1.8, 0.), base + vec3(side * 1.2, 2.4, 0.), 0.12, 0.12, green);
                            tube(&mut t, base + vec3(side * 1.2, 2.4, 0.), base + vec3(side * 1.2, 3.0, 0.), 0.12, 0.1, green);
                            ball(&mut t, base + vec3(0., 3.3, 0.), Vec3::splat(0.2), green);
                        }
                    }
                }
                // === VILLE style Amsterdam Drift (facades, fleurs, arche) — Ville de Nuit adaptee ===
                if n == 8 {
                    let brick = rgb(0xc4a484);
                    let brick2 = rgb(0xa67c52);
                    let cream = rgb(0xf0d8b8);
                    let teal = rgb(0x00897b);
                    let pink_f = rgb(0xf48fb1);
                    let yel_f = rgb(0xffeb3b);
                    let orange_f = rgb(0xff9800);
                    let red_f = rgb(0xff1744);
                    let white_f = rgb(0xfafafa);
                    // Facades immeubles type rue europeenne
                    if i % 5 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let base = w.edge(i, side * 15.5, 0.);
                            let floors = 3 + (i / 2) % 3;
                            let bw = 2.8 + (i % 3) as f32 * 0.4;
                            let col = [brick, brick2, cream, rgb(0xb0bec5)][(i / 2) % 4];
                            for f in 0..floors {
                                let y0 = f as f32 * 3.2;
                                let y1 = y0 + 3.0;
                                let fc = if f == floors - 1 { dim(col, 0.9) } else { col };
                                quad(&mut t, [base + vec3(-bw, y0, -bw), base + vec3(bw, y0, -bw), base + vec3(bw, y1, -bw), base + vec3(-bw, y1, -bw)], fc);
                                quad(&mut t, [base + vec3(-bw, y0, bw), base + vec3(-bw, y1, bw), base + vec3(bw, y1, bw), base + vec3(bw, y0, bw)], dim(fc, 0.85));
                                // Fenetres avec cadres
                                for wx in 0..2 {
                                    let fx = -bw * 0.5 + wx as f32 * bw * 0.7;
                                    // cadre
                                    quad(&mut t, [
                                        base + vec3(fx - 0.05, y0 + 0.6, -bw - 0.03),
                                        base + vec3(fx + 0.7, y0 + 0.6, -bw - 0.03),
                                        base + vec3(fx + 0.7, y0 + 2.4, -bw - 0.03),
                                        base + vec3(fx - 0.05, y0 + 2.4, -bw - 0.03),
                                    ], rgb(0x5d4037));
                                    let lit = if (i + f + wx) % 3 != 0 { rgb(0xfff9c4) } else { rgb(0x37474f) };
                                    quad(&mut t, [
                                        base + vec3(fx, y0 + 0.7, -bw - 0.05),
                                        base + vec3(fx + 0.6, y0 + 0.7, -bw - 0.05),
                                        base + vec3(fx + 0.6, y0 + 2.3, -bw - 0.05),
                                        base + vec3(fx, y0 + 2.3, -bw - 0.05),
                                    ], lit);
                                }
                            }
                            // Toit pente
                            let top = floors as f32 * 3.2;
                            tri(&mut t, base + vec3(0., top + 2.2, 0.), base + vec3(-bw - 0.3, top, -bw), base + vec3(bw + 0.3, top, -bw), rgb(0x6d4c41));
                            tri(&mut t, base + vec3(0., top + 2.2, 0.), base + vec3(bw + 0.3, top, bw), base + vec3(-bw - 0.3, top, bw), rgb(0x5d4037));
                        }
                    }
                    // Jardinières de tulipes le long de la piste
                    if i % 4 == 0 {
                        for side in [-1.0f32, 1.0] {
                            let pot = w.edge(i, side * 12.0, 0.);
                            // Bac
                            quad(&mut o, [pot + vec3(-0.8, 0., -0.4), pot + vec3(0.8, 0., -0.4), pot + vec3(0.8, 0.5, -0.4), pot + vec3(-0.8, 0.5, -0.4)], teal);
                            quad(&mut o, [pot + vec3(-0.8, 0., 0.4), pot + vec3(-0.8, 0.5, 0.4), pot + vec3(0.8, 0.5, 0.4), pot + vec3(0.8, 0., 0.4)], dim(teal, 0.85));
                            // Terre
                            quad(&mut o, [pot + vec3(-0.7, 0.5, -0.3), pot + vec3(0.7, 0.5, -0.3), pot + vec3(0.7, 0.5, 0.3), pot + vec3(-0.7, 0.5, 0.3)], rgb(0x5d4037));
                            // Tulipes (3)
                            for k in 0..3 {
                                let fx = -0.45 + k as f32 * 0.45;
                                let fcol = [pink_f, yel_f, orange_f, red_f, white_f][(i + k) % 5];
                                tube(&mut o, pot + vec3(fx, 0.5, 0.), pot + vec3(fx, 1.3, 0.), 0.04, 0.04, rgb(0x2e7d32));
                                ball(&mut o, pot + vec3(fx, 1.45, 0.), vec3(0.15, 0.2, 0.15), fcol);
                                // Petale haut
                                ball(&mut o, pot + vec3(fx, 1.55, 0.), vec3(0.1, 0.12, 0.1), dim(fcol, 0.9));
                            }
                        }
                    }
                    // Grande arche type entree (tous les 20 segments)
                    if i % 20 == 5 {
                        let green = rgb(0x1b5e20);
                        for side in [-1.0f32, 1.0] {
                            // Pilier
                            tube(&mut o, w.edge(i, side * 10.5, 0.), w.edge(i, side * 10.5, 8.5), 0.3, 0.3, green);
                            // Fleur sommitale
                            ball(&mut o, w.edge(i, side * 10.5, 9.0), Vec3::splat(0.5), pink_f);
                            ball(&mut o, w.edge(i, side * 10.5, 9.4), Vec3::splat(0.25), yel_f);
                        }
                        // Traverse
                        tube(&mut o, w.edge(i, -10.5, 7.5), w.edge(i, 10.5, 7.5), 0.25, 0.25, green);
                        // Panneau
                        quad(&mut o, [
                            w.edge(i, -5.0, 6.5), w.edge(i, 5.0, 6.5),
                            w.edge(i, 5.0, 8.8), w.edge(i, -5.0, 8.8)
                        ], rgb(0x004d40));
                        // Deco fleurs sur traverse
                        for k in 0..7 {
                            let x = -4.5 + k as f32 * 1.5;
                            let fc = [pink_f, yel_f, orange_f, red_f][k % 4];
                            ball(&mut o, w.edge(i, x, 8.0), Vec3::splat(0.28), fc);
                        }


                    // Boutique avec texture de vitrine (tous les 6 segments)
                    if i % 5 == 0 {
                        let mut shop_mesh = mesh(&shop_front);
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let sp = w.edge(i, side * 10.8, 0.);
                            let k = shop_mesh.vertices.len();
                            quad(&mut shop_mesh, [
                                sp + vec3(-3.5, 0.0, -1.5),
                                sp + vec3( 3.5, 0.0, -1.5),
                                sp + vec3( 3.5, 4.2, -1.5),
                                sp + vec3(-3.5, 4.2, -1.5),
                            ], WHITE);
                            if shop_mesh.vertices.len() >= k + 4 {
                                shop_mesh.vertices[k].uv = vec2(0., 1.);
                                shop_mesh.vertices[k+1].uv = vec2(1., 1.);
                                shop_mesh.vertices[k+2].uv = vec2(1., 0.);
                                shop_mesh.vertices[k+3].uv = vec2(0., 0.);
                                for v in &mut shop_mesh.vertices[k..] { v.normal.w = 2.8; }
                            }
                        }
                        w.meshes.push(shop_mesh);
                    }
                    // === Commerces / boutiques le long de la piste (Ville de Nuit) ===
                    if i % 4 == 0 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let shop_pos = w.edge(i, side * 10.5, 0.);
                            let sw = 3.2;
                            let sh = 3.5;
                            // Structure boutique (utilise shop_front texture via nouveau mesh plus bas, ici version coloree enrichie)
                            // Facade principale
                            quad(&mut t, [shop_pos + vec3(-sw, 0., -sw*0.4), shop_pos + vec3(sw, 0., -sw*0.4), shop_pos + vec3(sw, sh, -sw*0.4), shop_pos + vec3(-sw, sh, -sw*0.4)], rgb(0x3e2723));
                            // Vitrine
                            quad(&mut t, [shop_pos + vec3(-sw*0.7, 0.4, -sw*0.4-0.02), shop_pos + vec3(sw*0.7, 0.4, -sw*0.4-0.02), shop_pos + vec3(sw*0.7, sh*0.65, -sw*0.4-0.02), shop_pos + vec3(-sw*0.7, sh*0.65, -sw*0.4-0.02)], rgb(0x29b6f6));
                            // Enseigne
                            quad(&mut t, [shop_pos + vec3(-sw*0.8, sh*0.72, -sw*0.4-0.05), shop_pos + vec3(sw*0.8, sh*0.72, -sw*0.4-0.05), shop_pos + vec3(sw*0.8, sh*0.95, -sw*0.4-0.05), shop_pos + vec3(-sw*0.8, sh*0.95, -sw*0.4-0.05)], rgb(0xff1744));
                            // Auvent
                            quad(&mut o, [shop_pos + vec3(-sw*1.1, sh*0.7, -sw*0.4), shop_pos + vec3(sw*1.1, sh*0.7, -sw*0.4), shop_pos + vec3(sw*1.1, sh*0.7, -sw*0.4-1.2), shop_pos + vec3(-sw*1.1, sh*0.7, -sw*0.4-1.2)], rgb(0xd32f2f));
                            // Porte
                            quad(&mut t, [shop_pos + vec3(-0.4, 0., -sw*0.4-0.03), shop_pos + vec3(0.4, 0., -sw*0.4-0.03), shop_pos + vec3(0.4, 1.8, -sw*0.4-0.03), shop_pos + vec3(-0.4, 1.8, -sw*0.4-0.03)], rgb(0x5d4037));
                        }
                    }
                    // Immeubles plus hauts en arriere-plan avec plus de details
                    if i % 4 == 1 {
                        for side in [-1.0f32, 1.0].into_iter().filter(|&side| !(stand && side < 0.)) {
                            let bpos = w.edge(i, side * 22.0, 0.);
                            if w.p.iter().any(|q| q.distance(bpos) < 10.) { continue; }
                            let floors = 6 + (i % 5);
                            let bw = 2.2;
                            let body = rgb(0x263238);
                            for f in 0..floors {
                                let y0 = f as f32 * 3.5;
                                let y1 = y0 + 3.3;
                                quad(&mut t, [bpos + vec3(-bw, y0, -bw), bpos + vec3(bw, y0, -bw), bpos + vec3(bw, y1, -bw), bpos + vec3(-bw, y1, -bw)], body);
                                // Fenetres illuminees
                                for wx in 0..2 {
                                    let fx = -bw * 0.4 + wx as f32 * bw * 0.6;
                                    let lit = if (i + f + wx) % 4 != 0 { rgb(0xfff176) } else { rgb(0x1a237e) };
                                    quad(&mut t, [bpos + vec3(fx, y0 + 0.6, -bw - 0.04), bpos + vec3(fx + 0.5, y0 + 0.6, -bw - 0.04), bpos + vec3(fx + 0.5, y0 + 2.4, -bw - 0.04), bpos + vec3(fx, y0 + 2.4, -bw - 0.04)], lit);
                                }
                            }
                            // Toit
                            let top = floors as f32 * 3.5;
                            quad(&mut t, [bpos + vec3(-bw-0.2, top, -bw-0.2), bpos + vec3(bw+0.2, top, -bw-0.2), bpos + vec3(bw+0.2, top, bw+0.2), bpos + vec3(-bw-0.2, top, bw+0.2)], rgb(0x37474f));
                        }
                    }
                    }
                }
                // Galaxie Neon + Ville de Nuit : structures overhead

                if (n == 2 || n == 8) && i % 5 == 0 {
                    let neon = if n == 2 { rgb(0xe040fb) } else { rgb(0xff1744) };
                    let neon2 = if n == 2 { rgb(0x00e5ff) } else { rgb(0xffea00) };
                    let metal = rgb(0x455a64);
                    for side in [-1.0f32, 1.0] {
                        tube(&mut o, w.edge(i, side * 12.0, 0.), w.edge(i, side * 12.0, 10.0), 0.18, 0.18, metal);
                    }
                    tube(&mut o, w.edge(i, -12.0, 10.0), w.edge(i, 12.0, 10.0), 0.2, 0.2, metal);
                    let k = o.vertices.len();
                    tube(&mut o, w.edge(i, -12.0, 10.3), w.edge(i, 12.0, 10.3), 0.08, 0.08, neon);
                    // Anneau central
                    for a in 0..8 {
                        let t0 = a as f32 / 8. * std::f32::consts::TAU;
                        let t1 = (a + 1) as f32 / 8. * std::f32::consts::TAU;
                        let c = w.edge(i, 0., 8.5);
                        let p0 = c + vec3(t0.cos() * 3.5, t0.sin() * 1.2, 0.);
                        let p1 = c + vec3(t1.cos() * 3.5, t1.sin() * 1.2, 0.);
                        tube(&mut o, p0, p1, 0.1, 0.1, if a % 2 == 0 { neon } else { neon2 });
                    }
                    for v in &mut o.vertices[k..] { v.normal.w = 3.; }
                }
                if n == 8 && i % 9 == 4 {


                    for x in [-14.0f32, 14.0] {
                        let tip = w.edge(i, x * 0.7, 9.);
                        path(&mut o, &[w.edge(i, x, 0.), w.edge(i, x, 8.6), tip], 0.18, rgb(0x70747c));
                        let k = o.vertices.len();
                        ball(&mut o, tip, vec3(0.55, 0.3, 0.55), rgb(0xfff0b0));
                        for v in &mut o.vertices[k..] { v.normal.w = 3.; }
                        let k = o.vertices.len();
                        let col = Color::new(1., 0.85, 0.5, 0.45);
                        quad(&mut o, [w.edge(i + 299, x - x.signum() * 13., 0.07), w.edge(i + 299, x, 0.07), w.edge(i + 2, x, 0.07), w.edge(i + 2, x - x.signum() * 13., 0.07)], col);
                        for v in &mut o.vertices[k..] { v.normal.w = -2.; }
                    }
                }
                if i % 75 == 40 && n != 0 {
                    quad(&mut d, [w.edge(i, -15.5, 6.5), w.edge(i, 15.5, 6.5), w.edge(i, 15.5, 8.8), w.edge(i, -15.5, 8.8)], WHITE);
                    for x in [-15.5, 15.] { quad(&mut o, [w.edge(i, x, 0.), w.edge(i, x + 0.5 * x.signum(), 0.), w.edge(i, x + 0.5 * x.signum(), 8.8), w.edge(i, x, 8.8)], rgb(0x8a8a94)); }
                }
                let band = |m: &mut Mesh, x0: f32, y0: f32, x1: f32, y1: f32, col: Color| quad(m, [w.edge(i, x0, y0), w.edge(j, x0, y0), w.edge(j, x1, y1), w.edge(i, x1, y1)], col);
                for x in [-15.5, 15.5] { let top = if n == 0 { 1.05 } else { 1.7 }; quad(&mut d, [w.edge(i, x, 0.), w.edge(j, x, 0.), w.edge(j, x, top), w.edge(i, x, top)], WHITE); if n != 0 { quad(&mut fe, [w.edge(i, x, 1.7), w.edge(j, x, 1.7), w.edge(j, x, 3.8), w.edge(i, x, 3.8)], WHITE); } }
                for side in [-1.0f32, 1.0] {
                    if stand {
                        if side < 0. {
                            let seats = if n == 0 { [0xff7fb6, 0x7fdcc4, 0xffd36b, 0xb99bf5] } else { [0x2f62b8, 0xc23b4a, 0xd9982c, 0x2f8f58] };
                            for k in 0..6 {
                                let (x, y) = (-15. - k as f32 * 1.8, 0.8 + k as f32 * 1.5);
                                band(&mut o, x, y, x - 0.6, y + 1.2, rgb(seats[(i / 4) % 4]));
                                band(&mut o, x - 0.6, y + 1.2, x - 1.8, y + 1.5, rgb(if n == 0 { 0xffd6ea } else { 0x8a8a92 }));
                                for c in 0..5 {
                                    let seed = (i * 131 + k * 29 + c * 7 + 1) as f32;
                                    let h = |m: f32| ((seed * m).sin() * 43758.547).fract().abs();
                                    if h(12.9898) > 0.94 { continue; } // quelques places libres
                                    let f = (c as f32 + 0.3 + h(78.233) * 0.4) / 5.;
                                    let at = w.edge(i, x - 1.15, y + 1.3).lerp(w.edge(j, x - 1.15, y + 1.3), f);
                                    spectator(&mut s, at, 1.75 + h(3.71) * 0.3, (h(39.425) * 8.) as usize, h(5.317) > 0.5, i as f32 + f);
                                }
                            }
                            band(&mut o, -25.8, 0., -25.8, 13., rgb(if n == 0 { 0xffa6d0 } else { 0x5a5a66 }));
                            band(&mut o, -18., 13., -27., 14.5, if i % 5 == 0 { rgb(0xd62828) } else { WHITE });
                            if i % 5 == 0 { quad(&mut o, [w.edge(i, -18., 0.), w.edge(i, -18.4, 0.), w.edge(i, -18.4, 13.), w.edge(i, -18., 13.)], WHITE); }
                        }
                    } else if i % 4 == 0 {
                        let at = w.edge(i, side * rnd(16., 42.), 0.);
                        let h = rnd(7., 16.);
                        if n == 1 && i > 104 && i < 190 { continue; }
                        if w.p.iter().any(|q| q.distance(at) < 14.) { continue; }
                        let tint = rgb([0xff3b6b, 0xffb400, 0x22d3ee, 0x8b5cf6, 0x34d058][(i / 3) % 5]);
                        let top = at + vec3(0., h * 0.8, 0.);
                        match n {
                            // 0 prairie bonbon : voir candy.rs
                            0 => {}
                            // 1 plage corail : arbres texturés + mer
                            1 => {
                                // Tronc
                                tube(&mut o, at, at + vec3(0., h * 0.6, 0.), 0.2, 0.15, rgb(0x8d6e63));
                                // Feuillage texturé
                                let mut leaves = mesh(&leaf_tex);
                                let center = at + vec3(0., h * 0.85, 0.);
                                ball(&mut leaves, center, vec3(h * 0.45, h * 0.25, h * 0.45), WHITE);
                                for v in &mut leaves.vertices {
                                    let nrm = (v.position - center).normalize();
                                    v.uv = vec2(nrm.x * 0.5 + 0.5, nrm.z * 0.5 + 0.5);
                                    v.normal.w = 2.5;
                                }
                                extra_meshes.push(leaves);
                            }
                            // 2 ville / urbain : immeubles + lampadaires
                            2 => {
                                let floors = (3 + (i / 4) % 5) as f32;
                                let bw = 2.2 + (i % 3) as f32 * 0.6;
                                // Immeuble urbain
                                let cols = [rgb(0x455a64), rgb(0x546e7a), rgb(0x37474f), rgb(0x607d8b)][(i / 4) % 4];
                                // Building as stacked boxes
                                for f in 0..(floors as i32) {
                                    let y0 = f as f32 * 2.8;
                                    let y1 = y0 + 2.6;
                                    let col = if f % 2 == 0 { cols } else { dim(cols, 0.85) };
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(bw, y0, -bw), at + vec3(bw, y1, -bw), at + vec3(-bw, y1, -bw)], col);
                                    quad(&mut t, [at + vec3(-bw, y0, bw), at + vec3(-bw, y1, bw), at + vec3(bw, y1, bw), at + vec3(bw, y0, bw)], dim(col, 0.8));
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(-bw, y1, -bw), at + vec3(-bw, y1, bw), at + vec3(-bw, y0, bw)], dim(col, 0.7));
                                    quad(&mut t, [at + vec3(bw, y0, -bw), at + vec3(bw, y0, bw), at + vec3(bw, y1, bw), at + vec3(bw, y1, -bw)], dim(col, 0.9));
                                    // Fenêtres
                                    for wx in 0..3 {
                                        for wz in 0..2 {
                                            let fx = -bw + 0.5 + wx as f32 * (bw * 1.5 / 3.);
                                            let _fz = -bw + 0.6 + wz as f32 * bw;
                                            let lit = if (i + f as usize + wx) % 3 != 0 { rgb(0xffe082) } else { rgb(0x263238) };
                                            quad(&mut t, [
                                                at + vec3(fx, y0 + 0.5, -bw - 0.02),
                                                at + vec3(fx + 0.5, y0 + 0.5, -bw - 0.02),
                                                at + vec3(fx + 0.5, y0 + 1.8, -bw - 0.02),
                                                at + vec3(fx, y0 + 1.8, -bw - 0.02),
                                            ], lit);
                                        }
                                    }
                                }
                                // Toit
                                quad(&mut t, [at + vec3(-bw, floors * 2.8, -bw), at + vec3(bw, floors * 2.8, -bw), at + vec3(bw, floors * 2.8, bw), at + vec3(-bw, floors * 2.8, bw)], rgb(0x263238));
                                // Antenne
                                tube(&mut t, at + vec3(0., floors * 2.8, 0.), at + vec3(0., floors * 2.8 + 2.5, 0.), 0.08, 0.04, rgb(0x90a4ae));
                            }
                            // 3 Pic Glace : sapins enneiges texturés
                            3 => {
                                if (i / 3) % 2 == 0 {
                                    // Sapin texturé
                                    let mut fir = mesh(&needle_tex);
                                    for (r0, y0, y1) in [(2.8, 0.3, h * 0.45), (2.0, h * 0.3, h * 0.7), (1.3, h * 0.55, h * 0.95)] {
                                        cone(&mut fir, at, [r0, 0.15, y0, y1], 8, WHITE);
                                    }
                                    for v in &mut fir.vertices {
                                        v.uv = vec2(v.position.x * 0.3 + 0.5, v.position.y * 0.2);
                                        v.normal.w = 2.4;
                                    }
                                    extra_meshes.push(fir);
                                    tube(&mut o, at, at + vec3(0., h * 0.25, 0.), 0.25, 0.2, rgb(0x5d4037));
                                    // Neige sur le sommet
                                    ball(&mut o, at + vec3(0., h * 0.95, 0.), Vec3::splat(0.4), WHITE);
                                } else {
                                    // Rocher glace
                                    ball(&mut t, at + vec3(0., 1.5, 0.), vec3(2.2, 2.0, 1.8), rgb(0xb0bec5));
                                    ball(&mut t, at + vec3(1.2, 0.8, 0.5), vec3(1.4, 1.0, 1.2), WHITE);
                                    // Cristal
                                    for k in 0..3 {
                                        let a = k as f32 * 2.1;
                                        let tip = at + vec3(a.cos() * 0.8, 3.5 + k as f32 * 0.4, a.sin() * 0.8);
                                        tube(&mut t, at + vec3(0., 2.0, 0.), tip, 0.15, 0.03, rgb(0x81d4fa));
                                        ball(&mut t, tip, Vec3::splat(0.12), rgb(0xe1f5fe));
                                    }
                                }
                            }
                            // 4 Volcan Furieux : rochers lave, fumee, pics
                            4 => {
                                // Rocher volcanique
                                ball(&mut t, at + vec3(0., 1.0, 0.), vec3(h * 0.4, h * 0.3, h * 0.35), rgb(0x3e2723));
                                ball(&mut t, at + vec3(h * 0.25, 0.6, h * 0.15), vec3(h * 0.25, h * 0.2, h * 0.22), rgb(0x4e342e));
                                // Pic lave
                                let v = at + vec3(h * 0.35, 0., h * 0.2);
                                cone(&mut t, v, [h * 0.35, 0.4, 0., h * 0.7], 7, rgb(0x5d4037));
                                cone(&mut t, v, [0.5, 0., h * 0.65, h * 1.15], 7, rgb(0xff6d00));
                                ball(&mut t, v + vec3(0., h * 1.1, 0.), Vec3::splat(0.35), rgb(0xffab00));
                                // Petits jets lave
                                if (i / 3) % 2 == 0 {
                                    for k in 0..3 {
                                        let a = k as f32 * 2.0;
                                        tube(&mut t, at + vec3(a.cos(), 0.5, a.sin()), at + vec3(a.cos() * 0.5, 2.0 + k as f32 * 0.4, a.sin() * 0.5), 0.12, 0.04, rgb(0xff3d00));
                                    }
                                }
                            }
                            // 5 Desert : rochers, cactus (pyramides deja ailleurs)
                            5 => {
                                ball(&mut t, at + vec3(0., 0.8, 0.), vec3(h * 0.4, h * 0.28, h * 0.35), rgb(0xc4a35a));
                                ball(&mut t, at + vec3(h * 0.3, 0.5, -h * 0.2), vec3(h * 0.25, h * 0.18, h * 0.2), rgb(0xbcaaa4));
                                // Cactus
                                if (i / 3) % 2 == 0 {
                                    let green = rgb(0x6b8e3a);
                                    tube(&mut t, at + vec3(h * 0.4, 0., 0.), at + vec3(h * 0.4, 3.5, 0.), 0.28, 0.22, green);
                                    tube(&mut t, at + vec3(h * 0.4, 1.8, 0.), at + vec3(h * 0.4 + side * 1.3, 2.5, 0.), 0.14, 0.12, green);
                                    tube(&mut t, at + vec3(h * 0.4 + side * 1.3, 2.5, 0.), at + vec3(h * 0.4 + side * 1.3, 3.2, 0.), 0.12, 0.1, green);
                                    ball(&mut t, at + vec3(h * 0.4, 3.6, 0.), Vec3::splat(0.2), green);
                                }
                            }
                            // 6 néon / futuriste nuit : tours lumineuses + hologrammes
                            6 => {
                                let floors = (4 + (i / 4) % 6) as f32;
                                let bw = 1.8 + (i % 4) as f32 * 0.4;
                                let neon = [rgb(0x00e5ff), rgb(0xff00e5), rgb(0x76ff03), rgb(0xffea00)][(i / 4) % 4];
                                let body = rgb(0x1a237e);
                                for f in 0..(floors as i32) {
                                    let y0 = f as f32 * 3.2;
                                    let y1 = y0 + 3.0;
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(bw, y0, -bw), at + vec3(bw, y1, -bw), at + vec3(-bw, y1, -bw)], body);
                                    quad(&mut t, [at + vec3(-bw, y0, bw), at + vec3(-bw, y1, bw), at + vec3(bw, y1, bw), at + vec3(bw, y0, bw)], dim(body, 0.85));
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(-bw, y1, -bw), at + vec3(-bw, y1, bw), at + vec3(-bw, y0, bw)], dim(body, 0.75));
                                    quad(&mut t, [at + vec3(bw, y0, -bw), at + vec3(bw, y0, bw), at + vec3(bw, y1, bw), at + vec3(bw, y1, -bw)], dim(body, 0.9));
                                    // Bande néon
                                    quad(&mut t, [at + vec3(-bw - 0.05, y1 - 0.15, -bw), at + vec3(bw + 0.05, y1 - 0.15, -bw), at + vec3(bw + 0.05, y1, -bw), at + vec3(-bw - 0.05, y1, -bw)], neon);
                                    // Fenêtres allumées
                                    for wx in 0..2 {
                                        let fx = -bw * 0.6 + wx as f32 * bw * 0.8;
                                        quad(&mut t, [
                                            at + vec3(fx, y0 + 0.6, -bw - 0.03),
                                            at + vec3(fx + 0.6, y0 + 0.6, -bw - 0.03),
                                            at + vec3(fx + 0.6, y0 + 2.2, -bw - 0.03),
                                            at + vec3(fx, y0 + 2.2, -bw - 0.03),
                                        ], if (i + f as usize + wx) % 2 == 0 { rgb(0x80d8ff) } else { rgb(0x0d47a1) });
                                    }
                                }
                                // Sommet pyramide / antenne
                                cone(&mut t, at + vec3(0., floors * 3.2, 0.), [bw * 0.8, 0., 0., 2.5], 5, neon);
                                tube(&mut t, at + vec3(0., floors * 3.2 + 2.5, 0.), at + vec3(0., floors * 3.2 + 4.5, 0.), 0.1, 0.05, rgb(0xb0bec5));
                                ball(&mut t, at + vec3(0., floors * 3.2 + 4.6, 0.), Vec3::splat(0.25), neon);
                            }
                            // 7 Ponton Lagon : palmiers, jetee, bouees
                            7 => {
                                // Palmier tropical (allégé)
                                tube(&mut o, at, at + vec3(0., h * 0.8, 0.), 0.15, 0.1, rgb(0x6d4c41));
                                for k in 0..4 {
                                    let a = k as f32 * TAU / 7.;
                                    let tip = top + vec3(a.cos() * h * 0.5, -0.1, a.sin() * h * 0.5);
                                    path(&mut t, &[top, tip], 0.07, rgb(0x33691e));
                                }
                                // Pilier jetee
                                if (i / 3) % 2 == 0 {
                                    tube(&mut t, at + vec3(side * 2., -0.5, 0.), at + vec3(side * 2., 2.5, 0.), 0.2, 0.18, rgb(0x5d4037));
                                    quad(&mut t, [
                                        at + vec3(side * 1.5, 2.5, -1.2), at + vec3(side * 6.5, 2.5, -1.2),
                                        at + vec3(side * 6.5, 2.5, 1.2), at + vec3(side * 1.5, 2.5, 1.2),
                                    ], rgb(0x8d6e63));
                                }
                                // Bouee
                                ball(&mut t, at + vec3(side * -1.5, 0.4, 1.5), Vec3::splat(0.45), rgb(0xff5252));
                                ball(&mut t, at + vec3(side * -1.5, 0.4, 1.5), Vec3::splat(0.28), WHITE);
                            }
                            // 8 ville de nuit / cyber : gratte-ciels + néons
                            8 => {
                                let floors = (5 + (i / 4) % 7) as f32;
                                let bw = 2.0 + (i % 3) as f32 * 0.5;
                                let body = [rgb(0x212121), rgb(0x263238), rgb(0x1a237e), rgb(0x311b92)][(i / 4) % 4];
                                let neon = [rgb(0xff1744), rgb(0x00e5ff), rgb(0xeeff41), rgb(0xd500f9)][(i / 4) % 4];
                                for f in 0..(floors as i32) {
                                    let y0 = f as f32 * 3.5;
                                    let y1 = y0 + 3.3;
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(bw, y0, -bw), at + vec3(bw, y1, -bw), at + vec3(-bw, y1, -bw)], body);
                                    quad(&mut t, [at + vec3(-bw, y0, bw), at + vec3(-bw, y1, bw), at + vec3(bw, y1, bw), at + vec3(bw, y0, bw)], dim(body, 0.85));
                                    quad(&mut t, [at + vec3(-bw, y0, -bw), at + vec3(-bw, y1, -bw), at + vec3(-bw, y1, bw), at + vec3(-bw, y0, bw)], dim(body, 0.7));
                                    quad(&mut t, [at + vec3(bw, y0, -bw), at + vec3(bw, y0, bw), at + vec3(bw, y1, bw), at + vec3(bw, y1, -bw)], dim(body, 0.95));
                                    // Rangée de fenêtres
                                    for wx in 0..3 {
                                        let fx = -bw + 0.4 + wx as f32 * (2. * bw / 3.5);
                                        let lit = if (i * 3 + f as usize + wx) % 4 != 0 { rgb(0xfff59d) } else { rgb(0x0d47a1) };
                                        quad(&mut t, [
                                            at + vec3(fx, y0 + 0.5, -bw - 0.04),
                                            at + vec3(fx + 0.55, y0 + 0.5, -bw - 0.04),
                                            at + vec3(fx + 0.55, y0 + 2.5, -bw - 0.04),
                                            at + vec3(fx, y0 + 2.5, -bw - 0.04),
                                        ], lit);
                                    }
                                    // Bande néon horizontale
                                    if f % 2 == 0 {
                                        quad(&mut t, [at + vec3(-bw - 0.08, y1 - 0.2, -bw - 0.08), at + vec3(bw + 0.08, y1 - 0.2, -bw - 0.08), at + vec3(bw + 0.08, y1, -bw - 0.08), at + vec3(-bw - 0.08, y1, -bw - 0.08)], neon);
                                    }
                                }
                                // Couronne sommitale
                                cone(&mut t, at + vec3(0., floors * 3.5, 0.), [bw * 0.6, 0.2, 0., 3.], 6, neon);
                                tube(&mut t, at + vec3(0., floors * 3.5 + 3., 0.), at + vec3(0., floors * 3.5 + 5.5, 0.), 0.12, 0.05, rgb(0xb0bec5));
                                ball(&mut t, at + vec3(0., floors * 3.5 + 5.7, 0.), Vec3::splat(0.35), neon);
                            }
                            _ => if (i / 4) % 3 == 0 {
                                ball(&mut t, at + vec3(0., 0.5, 0.), vec3(3.2, 0.9, 1.3), rgb(0x8a4a22));
                                tube(&mut t, at, at + vec3(0., h, 0.), 0.15, 0.1, rgb(0x6a4020));
                                tri(&mut t, at + vec3(0., h, 0.), at + vec3(3., 1.8, 0.), at + vec3(0., 1.8, 0.), tint);
                            } else {
                                tube(&mut t, at, at + vec3(0., h * 0.3, 0.), 0.6, 0.55, rgb(0x7a5030));
                                ball(&mut t, at + vec3(0., h * 0.3, 0.), vec3(0.65, 0.25, 0.65), rgb(0xf0e0c0));
                            }
                        }
                    }
                    if !stand && i % 3 == 0 && n != 0 {
                        let (a, b) = (w.edge(i, side * 16., 0.), w.edge(j, side * 16., 0.));
                        let (up, f) = (vec3(0., 1., 0.), a.lerp(b, 0.4));
                        quad(&mut o, [a, a.lerp(b, 0.03), a.lerp(b, 0.03) + up * 7., a + up * 7.], rgb(0xbbbbc4));
                        quad(&mut o, [a + up * 5.4, f + up * 5.6, f + up * 6.8, a + up * 7.], if i % 10 == 0 { rgb(0xd61c28) } else { WHITE });
                    }
                }
                // Mer + bateaux pour Plage Corail (section dédiée)
                

            }
            // Piste quasi-unlit pour afficher la texture a pleine luminosite
            let tint = [WHITE, rgb(0xfff0e0), rgb(0xf0e0ff), rgb(0xf5faff), rgb(0xffe8e0), rgb(0xfff5e0), rgb(0xe8f0ff), WHITE, rgb(0xe8e8f0), rgb(0xe0f0e0)][n];
            for v in &mut r.vertices {
                v.normal.w = 2.8; // proche unlit (g > 2.5)
                v.color = tint.into();
            }
            if n == 2 || n == 6 || n == 8 { for v in t.vertices.iter_mut() { if v.normal.w < 1. { v.normal.w = 0.4; } } }
            if n == 6 { for v in o.vertices.iter_mut() { if v.normal.w >= 2.5 { /* keep unlit neon */ } else if v.normal.w < 0.5 { v.normal.w = 0.35; } } }

            if n == 8 { for v in d.vertices.iter_mut().chain(t.vertices.iter_mut()) { v.normal.w = 3.; } }

            w.meshes.extend([r, c, d, t, s, o, q, gv, fe].into_iter().flat_map(split));
            w.meshes.extend(extra_meshes.drain(..));
        }
        let mut sign = mesh(&load(include_bytes!("../assets/logo.png")));
        quad(&mut sign, [w.edge(3, -13., 8.8), w.edge(3, 13., 8.8), w.edge(3, 13., 14.3), w.edge(3, -13., 14.3)], WHITE);
        w.meshes.push(sign);
        for i in (20..N).step_by(24).filter(|_| n != 0) {
            let mut fl = mesh(&white);
            let sag = |x: f32| 7.8 - 1.5 * (1. - (x / 12.).powi(2));
            for k in 0..14 {
                let x = -12. + k as f32 * 1.73;
                tri(&mut fl, w.edge(i, x, sag(x)), w.edge(i, x + 1.4, sag(x + 1.4)), w.edge(i, x + 0.7, sag(x + 0.7) - 1.3), rgb([0xff3b6b, 0xffc21f, 0x22d3ee, 0x8b5cf6, 0x34d058][k % 5]));
            }
            w.meshes.push(fl);
        }
        let mut z = mesh(&white);
        for &(u, x, kind) in &w.zones {
            let i = u as usize;
            let col = rgb([0xff2d6b, 0xff9a00, 0x1aa8ff][kind]);
            let pt = |side: f32, f: f32| { let y = if kind == 0 { 0.04 + f * 1.7 } else { 0.04 }; w.edge(i, x + side * 3., y).lerp(w.edge(i + 1, x + side * 3., y), f) };
            for k in 0..4 {
                let (a, b) = (k as f32 / 6., (k + 1) as f32 / 6.);
                quad(&mut z, [pt(-1., a), pt(1., a), pt(1., b), pt(-1., b)], if k % 2 == 0 { col } else if kind == 2 { rgb(0x5cc8ff) } else { rgb(0xffe94a) });
            }
            if kind == 0 { for side in [-1.0f32, 1.0] { tri(&mut z, pt(side, 0.), pt(side, 1.), w.edge(i + 1, x + side * 3., 0.), dim(col, 0.6)); } }
        }
        for v in &mut z.vertices { v.normal.w = 0.5; }
        w.meshes.push(z);
        let mut c = mesh(&check);
        quad(&mut c, [w.edge(0, -9.5, 0.04), w.edge(0, 9.5, 0.04), w.edge(1, 9.5, 0.04), w.edge(1, -9.5, 0.04)], WHITE);
        quad(&mut c, [w.edge(1, -15.5, 7.), w.edge(1, 15.5, 7.), w.edge(1, 15.5, 9.), w.edge(1, -15.5, 9.)], WHITE);
        for x in [-15.5, 15.5].into_iter().filter(|_| n != 0) { quad(&mut c, [w.edge(1, x, 0.), w.edge(1, x + 0.6 * x.signum(), 0.), w.edge(1, x + 0.6 * x.signum(), 7.), w.edge(1, x, 7.)], rgb(0x888890)); }
        w.meshes.push(c);
        w
    }
}

// Ciel puis circuit ; laisse la caméra 3D et le matériau actifs
// Plage Corail : île de sable, mer animée, écume, bateaux, phare et parasols
fn seaside(w: &mut World) {
    let sand = load(include_bytes!("../assets/beach.png"));
    let water = load(include_bytes!("../assets/sea.png"));
    let cloth = load(include_bytes!("../assets/cloth.png"));
    let planks = load(include_bytes!("../assets/planks.png"));
    let path = w.p.clone();
    // point situé à `d` unités vers le large depuis le milieu de la piste
    let shore = |i: usize, d: f32, y: f32| { let q = path[i % N] * vec3(1., 0., 1.); q + q.normalize() * d + vec3(0., y, 0.) };
    let strip = |m: &mut Mesh, k: usize, (d0, y0): (f32, f32), (d1, y1): (f32, f32), col: Color, scale: f32, gloss: f32| {
        let (i, j, start) = (k * 3, k * 3 + 3, m.vertices.len());
        quad(m, [shore(i, d0, y0), shore(j, d0, y0), shore(j, d1, y1), shore(i, d1, y1)], col);
        for v in &mut m.vertices[start..] { v.uv = vec2(v.position.x, v.position.z) / scale; v.normal = vec4(0., 1., 0., gloss); }
    };
    let ring = |m: &mut Mesh, a: (f32, f32), b: (f32, f32), col: Color, scale: f32, gloss: f32| { for k in 0..100 { strip(m, k, a, b, col, scale, gloss); } };
    let (mut land, mut sea) = (mesh(&sand), mesh(&water));
    for k in 0..100 {
        let (a, b, o, start) = (shore(k * 3, -60., -0.15), shore(k * 3 + 3, -60., -0.15), vec3(0., -0.15, 0.), land.vertices.len());
        quad(&mut land, [o, o, b, a], WHITE);
        for v in &mut land.vertices[start..] { v.uv = vec2(v.position.x, v.position.z) / 14.; v.normal = vec4(0., 1., 0., 0.); }
    }
    let mut surface = mesh(&water);
    for k in 0..100usize {
        if k >= 36 && k < 62 {
            strip(&mut land, k, (-60., -0.15), (-30., -0.15), WHITE, 14., 0.);
            strip(&mut land, k, (30., -0.15), (44., -0.15), WHITE, 14., 0.);
            strip(&mut land, k, (-28., -9.5), (28., -9.5), rgb(0xd8c8a0), 14., 0.);
            let start = land.vertices.len();
            strip(&mut land, k, (-30., -0.15), (-28., -9.5), rgb(0xa08868), 14., 0.);
            strip(&mut land, k, (28., -9.5), (30., -0.15), rgb(0xa08868), 14., 0.);
            for v in &mut land.vertices[start..] { v.uv = vec2(v.position.x + v.position.z, v.position.y) / 8.; }
            strip(&mut surface, k, (-30., -0.72), (30., -0.72), Color::new(0.45, 0.9, 1.0, 0.42), 14., -4.);
        } else {
            strip(&mut land, k, (-60., -0.15), (44., -0.15), WHITE, 14., 0.);
        }
    }
    for i in [108, 186] { quad(&mut land, [shore(i, -30., -9.5), shore(i, 30., -9.5), shore(i, 30., -0.15), shore(i, -30., -0.15)], rgb(0x8a7458)); }
    w.water.push(surface);
    ring(&mut land, (44., -0.15), (54., -1.0), rgb(0xc9a878), 14., 0.);
    ring(&mut sea, (49.5, -0.6), (53., -0.66), rgb(0xffffff), 6., -4.);
    ring(&mut sea, (52., -0.72), (130., -0.72), rgb(0xc8fff0), 34., -4.);
    ring(&mut sea, (130., -0.72), (1300., -0.72), rgb(0x78bcf0), 55., -4.);
    w.meshes.push(land);
    w.meshes.push(sea);
    let (mut hulls, mut sails) = (mesh(&planks), mesh(&cloth));
    for k in 0..30usize {
        let i = k * 10 + 5;
        let at = shore(i, 64. + ((k * 37) % 70) as f32, -0.75);
        let f = (shore(i + 3, 0., 0.) - shore(i, 0., 0.)).normalize();
        let r = vec3(-f.z, 0., f.x);
        let pt = |x: f32, y: f32, z: f32| at + r * x + vec3(0., y, 0.) + f * z;
        let paint = rgb([0xe8333f, 0x1f6fd0, 0xffb400, 0x169a6a][k % 4]);
        for st in [(-4.0f32, 1.2f32), (-2., 1.7), (0.5, 1.75), (2.8, 1.1), (4.6, 0.05)].windows(2) {
            let ((z0, w0), (z1, w1)) = (st[0], st[1]);
            for x in [-1.0f32, 1.0] {
                quad(&mut hulls, [pt(x * w0 * 0.5, 0., z0), pt(x * w1 * 0.5, 0., z1), pt(x * w1, 1.0, z1), pt(x * w0, 1.0, z0)], WHITE);
                quad(&mut hulls, [pt(x * w0, 1.0, z0), pt(x * w1, 1.0, z1), pt(x * w1, 1.5, z1), pt(x * w0, 1.5, z0)], paint);
            }
            quad(&mut hulls, [pt(-w0, 1.3, z0), pt(w0, 1.3, z0), pt(w1, 1.3, z1), pt(-w1, 1.3, z1)], rgb(0xf0dcb4));
        }
        tube(&mut hulls, pt(0., 1.3, 0.3), pt(0., 10.5, 0.3), 0.15, 0.09, rgb(0xc89060));
        tri(&mut sails, pt(0., 10.2, 0.15), pt(0., 2.3, 0.15), pt(0.6, 2.4, -4.0), if k % 3 == 0 { paint } else { WHITE });
        tri(&mut sails, pt(0., 8.8, 0.5), pt(0., 2.0, 0.5), pt(0.3, 2.0, 4.3), rgb(0xfff4dc));
        tri(&mut sails, pt(0., 11.3, 0.3), pt(0., 10.5, 0.3), pt(0., 10.9, -1.0), paint);
    }
    // étoiles de mer, algues et coraux dans la fosse et au bord de la piste
    let mut bed = mesh(&cloth);
    for k in 0..96usize {
        let i = 114 + (k * 7) % 66;
        let side = if k % 2 == 0 { 1. } else { -1. };
        let verge = k % 3 == 0;
        let d = side * if verge { 10.2 + (k % 3) as f32 } else { 16. + ((k * 5) % 11) as f32 };
        let at = shore(i, d, if verge { dive(i as f32) + 0.08 } else { -9.45 });
        let col = rgb([0xff7a2a, 0xe8333f, 0xff6fa8, 0xffc22a][k % 4]);
        if verge || k % 3 == 1 {
            let size = if verge { 1.1 } else { 2.0 };
            let point = |a: f32, r: f32| at + vec3(a.cos() * r, 0.02, a.sin() * r);
            for n in 0..5 {
                let a = n as f32 / 5. * TAU + k as f32;
                for turn in [-0.63f32, 0.63] { tri(&mut bed, at + vec3(0., size * 0.35, 0.), point(a, size), point(a + turn, size * 0.4), col); }
                ball(&mut bed, at + vec3(a.cos() * size * 0.45, size * 0.2, a.sin() * size * 0.45), Vec3::splat(size * 0.08), rgb(0xfff0d0));
            }
        } else if k % 6 == 2 {
            let mut low = at;
            for n in 0..5 {
                let high = low + vec3(((n + k) as f32 * 1.7).sin() * 0.5, 1.1, 0.);
                tube(&mut bed, low, high, 0.24 - n as f32 * 0.04, 0.2 - n as f32 * 0.04, rgb(if n % 2 == 0 { 0x2f9a4a } else { 0x52c060 }));
                low = high;
            }
        } else {
            for n in 0..5 {
                let a = n as f32 * 1.26;
                let tip = at + vec3(a.cos() * 1.3, 1.6 + (n % 3) as f32 * 0.6, a.sin() * 1.3);
                tube(&mut bed, at, tip, 0.35, 0.16, col);
                ball(&mut bed, tip, Vec3::splat(0.26), col);
            }
        }
        if k % 16 == 15 { w.meshes.extend(split(std::mem::replace(&mut bed, mesh(&cloth)))); }
    }
    let plain = tex(2, 2, |_, _| WHITE);
    for col in [0xff7a1a, 0xffd21f, 0x3fa0ff, 0xff4f9a] {
        let mut fish = mesh(&plain);
        let col = rgb(col);
        ball(&mut fish, Vec3::ZERO, vec3(0.35, 0.62, 1.1), col);
        ball(&mut fish, vec3(0., 0., 0.05), vec3(0.37, 0.6, 0.16), WHITE);
        tri(&mut fish, vec3(0., 0., -0.95), vec3(0., 0.7, -1.9), vec3(0., -0.7, -1.9), col);
        tri(&mut fish, vec3(0., 0.55, 0.3), vec3(0., 1.1, -0.5), vec3(0., 0.45, -0.6), col);
        for x in [-0.27f32, 0.27] { ball(&mut fish, vec3(x, 0.16, 0.72), Vec3::splat(0.16), WHITE); ball(&mut fish, vec3(x * 1.45, 0.16, 0.78), Vec3::splat(0.08), BLACK); }
        w.fish.push(fish);
    }
    let mut bubble = mesh(&plain);
    ball(&mut bubble, Vec3::ZERO, Vec3::ONE, rgb(0xd8f6ff));
    for v in &mut bubble.vertices { v.normal.w = 2.; }
    w.bubble.push(bubble);
    // phare sur son rocher
    let at = shore(75, 80., -0.8);
    ball(&mut sails, at, vec3(9., 2.6, 9.), rgb(0x8a8078));
    for k in 0..6 {
        let (y, t) = (1.8 + k as f32 * 3.2, k as f32 * 0.22);
        cone(&mut sails, at, [3.3 - t, 3.08 - t, y, y + 3.2], 14, rgb(if k % 2 == 0 { 0xd8262e } else { 0xf8f4ea }));
    }
    let start = sails.vertices.len();
    cone(&mut sails, at, [1.6, 1.6, 21., 23.4], 12, rgb(0xfff2a0));
    for v in &mut sails.vertices[start..] { v.normal.w = 3.; }
    cone(&mut sails, at, [2.3, 0., 23.4, 26.], 12, rgb(0xc4202a));
    w.meshes.extend(split(hulls));
    w.meshes.extend(split(sails));
    // palmiers des deux côtés de la piste, groupés par deux emplacements
    let (mut trunks, mut leaves) = (mesh(&planks), mesh(&cloth));
    for (n, i) in (24..N - 20).step_by(12).enumerate() {
        for d in [-18.0f32, 17.5].into_iter().filter(|&d| !(104..190).contains(&i) && !(d > 0. && near_stands(i))) {
            let mut top = shore(i, d, -0.15);
            for k in 0..4 {
                let next = top + vec3(0.12 * k as f32, 1.6, 0.);
                tube(&mut trunks, top, next, 0.34 - 0.04 * k as f32, 0.3 - 0.04 * k as f32, rgb(if k % 2 == 0 { 0xc8955a } else { 0xb07c46 }));
                top = next;
            }
            for k in 0..8 {
                let a = k as f32 / 8. * TAU + n as f32;
                let (dir, side) = (vec3(a.cos(), 0., a.sin()), vec3(-a.sin(), 0., a.cos()));
                let (mid, tip) = (top + dir * 1.8 + vec3(0., 0.6, 0.), top + dir * 3.6 - vec3(0., 0.6, 0.));
                let col = rgb(if k % 2 == 0 { 0x2f9a3a } else { 0x46b83f });
                tri(&mut leaves, top, mid + side * 0.8, mid - side * 0.8, col);
                tri(&mut leaves, mid + side * 0.8, tip, mid - side * 0.8, col);
            }
            for k in 0..3 { let a = k as f32 * 2.1; ball(&mut trunks, top + vec3(a.cos() * 0.35, -0.25, a.sin() * 0.35), Vec3::splat(0.28), rgb(0x6b4424)); }
        }
        if n % 2 == 1 || i + 12 >= N - 20 {
            w.meshes.extend(split(std::mem::replace(&mut trunks, mesh(&planks))));
            w.meshes.extend(split(std::mem::replace(&mut leaves, mesh(&cloth))));
        }
    }
    // parasols, serviettes, ballons et planches de surf, groupés par quatre
    let (mut wood, mut fabric) = (mesh(&planks), mesh(&cloth));
    for k in 0..75usize {
        let i = k * 4 + 1;
        if i > 20 && i < N - 20 && !(104..190).contains(&i) && !near_stands(i) {
            let base = shore(i, 22. + ((k * 7) % 18) as f32, -0.12);
            let (c0, c1) = [(0xff4d4d, 0xffffff), (0x2f8fff, 0xfff2a8), (0xff9a1f, 0x20c0b0)][k % 3];
            tube(&mut wood, base, base + vec3(0.25, 3.4, 0.), 0.09, 0.08, WHITE);
            let top = base + vec3(0.27, 4.0, 0.);
            let rim = |n: usize| { let a = n as f32 / 12. * TAU; base + vec3(0.25 + a.cos() * 2.4, 2.9, a.sin() * 2.4) };
            for n in 0..12 {
                let col = rgb(if n % 2 == 0 { c0 } else { c1 });
                tri(&mut fabric, top, rim(n), rim(n + 1), col);
                tri(&mut fabric, rim(n), rim(n + 1), (rim(n) + rim(n + 1)) * 0.5 - vec3(0., 0.4, 0.), col);
            }
            let towel = base + vec3(1.6, 0.05, -1.6);
            for n in 0..5 {
                let z = n as f32 * 0.65;
                quad(&mut fabric, [towel + vec3(0., 0., z), towel + vec3(1.8, 0., z), towel + vec3(1.8, 0., z + 0.65), towel + vec3(0., 0., z + 0.65)], rgb(if n % 2 == 0 { c0 } else { 0xfff8ee }));
            }
            if k % 3 == 0 { ball(&mut fabric, base + vec3(-1.7, 0.6, 1.1), Vec3::splat(0.6), rgb(c1)); ball(&mut fabric, base + vec3(-1.7, 1.12, 1.1), vec3(0.25, 0.12, 0.25), rgb(c0)); }
            if k % 4 == 1 { ball(&mut wood, base + vec3(-2.4, 1.6, -0.8), vec3(0.5, 1.8, 0.12), rgb(c0)); ball(&mut wood, base + vec3(-2.4, 1.6, -0.8), vec3(0.12, 1.75, 0.15), WHITE); }
        }
        if k % 4 == 3 || k == 74 {
            w.meshes.extend(split(std::mem::replace(&mut wood, mesh(&planks))));
            w.meshes.extend(split(std::mem::replace(&mut fabric, mesh(&cloth))));
        }
    }
}

// profondeur de la piste sur la Plage Corail : plongée entre les segments 110 et 182
fn dive(u: f32) -> f32 {
    let smooth = |x: f32| { let k = x.clamp(0., 1.); k * k * (3. - 2. * k) };
    -8. * smooth((u - 110.) / 12.) * smooth((182. - u) / 12.)
}
fn scene(w: &World, eye: Vec3, target: Vec3, fovy: f32, rot: f32, sw: f32, sh: f32) {
    clear_background(if eye.y < -0.72 { Color::new(0.02, 0.3, 0.45, 1.) } else { BLACK });
    flat(rot, sw, sh);
    let (d, tw) = (target - eye, sw * 1.5);
    let off = (d.x.atan2(d.z) / TAU * 3. * tw).rem_euclid(tw);
    for k in -1..2 {
        if eye.y >= -0.72 { draw_texture_ex(&w.sky, off + k as f32 * tw, 0., WHITE, DrawTextureParams { dest_size: Some(vec2(tw + 1., sh * 0.43)), ..Default::default() }); }
    }
    set_camera(&Camera3D { position: eye, target, up: vec3(0., 1., 0.), fovy, aspect: Some(sw / sh), z_near: 0.4, z_far: 800., ..Default::default() });
    w.mat.set_uniform("eye", eye);
    w.mat.set_uniform("rot", rot);
    w.mat.set_uniform("time", (get_time() % 1000.) as f32);
    gl_use_material(&w.mat);
    for m in &w.back { draw_mesh(m); }
    for (i, m) in w.meshes.iter().enumerate() {
        if i < 5 || m.vertices.first().map_or(false, |v| v.position.distance(eye) < 280.) { draw_mesh(m); }
    }
}
struct Car { u: f32, x: f32, v: f32, top: f32, lane: f32, spin: f32, m: Vec<Mesh>, far: Vec<Mesh>, boost: f32, stun: f32, y: f32, vy: f32 }
struct Race { w: World, cars: Vec<Car>, t: f32, steer: f32, rank: Option<usize>, item: usize, shield: f32, boxes: [f32; 12], jelly: Vec<(f32, f32)>, gift: Mesh, bombs: Vec<(f32, f32, f32)>, booms: Vec<(f32, f32, f32)>, banana: Mesh, bomb: Mesh, beam: Mesh, buddy: [Mesh; 2], throw: f32, flying: Vec<(f32, f32, f32, f32)> }

#[macroquad::main(window_conf)]
async fn main() {
    
    audio::start();
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")).expect("police");
    let white = load(include_bytes!("../assets/wheel.png"));
    let livery = tex(2, 2, |_, _| WHITE);
    let bodies = kart_bodies();
    let [logo, _helmet, fr, uk, flip_icon] = [load(include_bytes!("../assets/logo.png")), load(include_bytes!("../assets/helmet.png")), load(include_bytes!("../assets/fr.png")), load(include_bytes!("../assets/uk.png")), load(include_bytes!("../assets/flip.png"))];
    let mut preview: Option<((usize, usize), Vec<Mesh>)> = None;
    let _sides = [load(include_bytes!("../assets/side0.png")), load(include_bytes!("../assets/side1.png")), load(include_bytes!("../assets/side2.png")), load(include_bytes!("../assets/side3.png")), load(include_bytes!("../assets/side4.png"))];
    let _dets = [load(include_bytes!("../assets/det0.png")), load(include_bytes!("../assets/det1.png")), load(include_bytes!("../assets/det2.png")), load(include_bytes!("../assets/det3.png")), load(include_bytes!("../assets/det4.png"))];
    let maps = [load(include_bytes!("../assets/map_sugar.png")), load(include_bytes!("../assets/map1.png")), load(include_bytes!("../assets/map2.png")), load(include_bytes!("../assets/map3.png")), load(include_bytes!("../assets/map4.png")), load(include_bytes!("../assets/map5.png")), load(include_bytes!("../assets/map6.png")), load(include_bytes!("../assets/map7.png")), load(include_bytes!("../assets/map8.png")), load(include_bytes!("../assets/map0.png"))];
    let art = [load(include_bytes!("../assets/c3.png")), load(include_bytes!("../assets/c2.png")), load(include_bytes!("../assets/c1.png")), load(include_bytes!("../assets/go0.png")), load(include_bytes!("../assets/go1.png"))];
    let icons = [load(include_bytes!("../assets/it0.png")), load(include_bytes!("../assets/it1.png")), load(include_bytes!("../assets/it2.png")), load(include_bytes!("../assets/it3.png"))];
    let pilots = [load(include_bytes!("../assets/p0.png")), load(include_bytes!("../assets/p1.png")), load(include_bytes!("../assets/p2.png")), load(include_bytes!("../assets/p3.png")), load(include_bytes!("../assets/p4.png")), load(include_bytes!("../assets/p5.png")), load(include_bytes!("../assets/p6.png")), load(include_bytes!("../assets/p7.png"))];
    let karts = [load(include_bytes!("../assets/k0.png")), load(include_bytes!("../assets/k1.png")), load(include_bytes!("../assets/k2.png")), load(include_bytes!("../assets/k3.png"))];
    let colors = [0xffd21f, 0x22c55e, 0xff4d8d, 0x22a7ff, 0xff7a00, 0x9b5cff, 0xff7043, 0xe0e0e0].map(rgb);
        let (mut model, mut color, mut circuit, mut flip) = (0, 0, 0, 1.0f32);
    let mut race: Option<Race> = None;
    let mut lang = 0usize;
    let mut bg: Option<(usize, World)> = None;
    loop {
        // Force fullscreen chaque frame pour cacher la topbar Ubuntu Touch
        set_fullscreen(true);
        let (rw, rh, dt) = (screen_width(), screen_height(), get_frame_time().min(0.04));
        // Force paysage : on ignore le mode portrait systeme
        let _port = false;
        let (sw, sh) = (rw.max(rh), rw.min(rh));
        let rot = 0.0f32;
        let turn = |p: Vec2| if rot > 0. { vec2(rh - p.y, p.x) } else if rot < 0. { vec2(p.y, rw - p.x) } else { p };
        let s = (sh / 720.).min(sw / 1280.);
        let (vw, vh) = (sw / s, sh / s);
        let tap = is_mouse_button_pressed(MouseButton::Left).then(|| turn(mouse_position().into()) / s);
        let text = |t: &str, x: f32, y: f32, size: f32, c: Color| {
            draw_text_ex(t, x * s, y * s, TextParams { font: Some(&font), font_size: (size * s) as u16, color: c, ..Default::default() });
        };
        let button = |label: &str, x: f32, y: f32, w: f32, h: f32, on: bool| {
            draw_rectangle(x * s, y * s, w * s, h * s, if on { rgb(0xe10600) } else { Color::new(0., 0., 0., 0.55) });
            draw_rectangle_lines(x * s, y * s, w * s, h * s, 3. * s, WHITE);
            text(label, x + 14., y + h / 2. + 10., 28., WHITE);
            tap.map_or(false, |p| Rect::new(x, y, w, h).contains(p))
        };
        let mut quit = false;
        
        if let Some(r) = race.as_mut() {
            r.t += dt;
            if r.t >= 1. && r.t < 3.5 && r.t as i32 != (r.t - dt) as i32 { audio::play(if r.t >= 3. { audio::GO } else { audio::BEEP }); }
            let go = r.t > 3.;
            let mut ts: Vec<Vec2> = touches().iter().filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)).map(|t| turn(t.position) / s).collect();
            let key = |k| is_key_down(k) as i32 as f32;
            let mut steer = key(KeyCode::Right) - key(KeyCode::Left);
            if ts.is_empty() && is_mouse_button_down(MouseButton::Left) { ts.push(turn(mouse_position().into()) / s); }
            let (gas_zone, brake_zone) = (Rect::new(vw - 210., vh - 240., 190., 220.), Rect::new(vw - 420., vh - 190., 190., 170.));
            let (mut gas, mut brake) = (is_key_down(KeyCode::Up), is_key_down(KeyCode::Down));
            let mut use_it = is_key_down(KeyCode::Space);
            for p in &ts {
                if p.x < 480. && p.y > vh - 320. { steer = ((p.x - 220.) / 130.).clamp(-1., 1.); }
                gas |= gas_zone.contains(*p);
                brake |= brake_zone.contains(*p);
                use_it |= Rect::new(vw - 200., vh - 430., 170., 170.).contains(*p);
            }
            r.steer += (steer.clamp(-1., 1.) - r.steer) * (dt * 10.).min(1.);
            let lead = r.cars[0].u;
            let snap: Vec<(f32, f32)> = r.cars.iter().map(|c| (c.u, c.x)).collect();
            for (i, c) in r.cars.iter_mut().enumerate() {
                if !go { break; }
                let (_, _, _, len, curve) = r.w.frame(c.u);
                let ahead = r.w.frame(c.u + c.v / 15.).4.abs();
                let mut dec = 60.0f32;
                let (mut target, mut acc) = (c.top, [34., 31., 29., 38.][if i == 0 { model } else { i % 4 }]);
                if i == 0 {
                    if !gas { target = 0.; dec = 14.; }
                    if brake { target = 0.; dec = 60.; }
                    if r.rank.is_some() { target = 30.; }
                    let grip = [15.5, 14., 12., 16.5][model];
                    c.x += (r.steer * grip * (c.v / 35.).min(1.) - curve * c.v * c.v * 0.12) * dt;
                } else {
                    target *= (1. - ahead * 8.).clamp(0.82, 1.);
                    if c.u < lead - 4. { target *= 1.1; } else if c.u > lead + 30. { target *= 0.96; }
                    let mut lane = c.lane + (r.t * 0.4 + i as f32).sin() * 2.;
                    for &(ou, ox) in &snap {
                        let d = (ou - c.u) * 6.;
                        if d > 0.5 && d < 16. && (ox - c.x).abs() < 4. { lane = (ox + if c.x >= ox { 5.5 } else { -5.5 }).clamp(-8.5, 8.5); }
                    }
                    c.x += (lane - c.x).clamp(-8., 8.) * dt;
                    acc *= 1.15;
                }
                if c.x.abs() > 10.5 { target = target.min(38.); }
                for &(zu, zx, kind) in &r.w.zones {
                    let d = (c.u.rem_euclid(N as f32) - zu).abs();
                    // Detection plus etroite pour eviter les sauts fantomes
                    if c.y <= 0. && d < 0.6 && (c.x - zx).abs() < 2.4 {
                        match kind { 0 => { c.y = 1.3; c.vy = 8. + c.v * 0.07; } 1 => c.boost = c.boost.max(0.8), _ => if c.v > 35. { c.v *= 1. - dt * 2.5; } }
                    }
                }
                if c.y > 0. {
                    c.vy -= 30. * dt;
                    c.y += c.vy * dt;
                    if c.y <= 0. { c.y = 0.; c.vy = 0.; c.boost = c.boost.max(0.4); }
                }

                if c.boost > 0. { target = c.top * 1.45; acc = 90.; }
                if r.w.frame(c.u).0.y < -1.2 { target = target.min(52.); }
                if c.stun > 0. { target = 8.; }
                c.boost -= dt;
                c.stun -= dt;
                c.v += (target - c.v).clamp(-dec * dt, acc * ((if c.boost > 0. { 1.7 } else { 1.1 }) - c.v / c.top).max(0.) * dt);
                c.x = c.x.clamp(-13.5, 13.5);
                if i == 0 && c.x.abs() >= 13.5 && c.v > 25. { audio::play(audio::CRASH); }
                c.u += c.v * dt / len;
                c.spin += (c.v * 2.).min(16.) * dt;
            }
            for i in 0..r.cars.len() {
                for j in i + 1..r.cars.len() {
                    let len = r.w.frame(r.cars[i].u).3;
                    let (left, right) = r.cars.split_at_mut(j);
                    let (a, b) = (&mut left[i], &mut right[0]);
                    let n = N as f32;
                    let dz = ((b.u - a.u + n / 2.).rem_euclid(n) - n / 2.) * len;
                    let dx = b.x - a.x;
                    let (px, pz) = (3.8 - dx.abs(), 4.8 - dz.abs());
                    if px <= 0. || pz <= 0. || (a.y - b.y).abs() > 1.5 { continue; }
                    if px / 3.8 < pz / 4.8 {
                        let push = px * 0.5 * dx.signum();
                        a.x = (a.x - push).clamp(-13.5, 13.5);
                        b.x = (b.x + push).clamp(-13.5, 13.5);
                        a.v *= 1. - dt * 0.6;
                        b.v *= 1. - dt * 0.6;
                    } else {
                        let push = pz * 0.5 / len * dz.signum();
                        a.u -= push;
                        b.u += push;
                        let (rear, front) = if dz > 0. { (a, b) } else { (b, a) };
                        let d = rear.v - front.v;
                        if d > 0. {
                            rear.v -= d * 0.85;
                            front.v += d * 0.5;
                            if i == 0 && d > 6. { audio::play(audio::CRASH); }
                        }
                    }
                }
            }
            let n = N as f32;
            let near = |a: f32, b: f32| (a - b + n / 2.).rem_euclid(n) - n / 2.;
            for (k, cool) in r.boxes.iter_mut().enumerate() {
                *cool -= dt;
                let (bu, bx): (f32, f32) = ([55., 130., 205., 265.][k / 3], [-4., 0., 4.][k % 3]);
                for (i, c) in r.cars.iter_mut().enumerate() {
                    if *cool <= 0. && near(c.u, bu).abs() < 0.5 && (c.x - bx).abs() < 2. {
                        *cool = 4.;
                        if i == 0 { if r.item == 0 { r.item = rnd(1usize, 5); audio::play(audio::BEEP); } }
                        else if rnd(0., 1.) < 0.3 { r.jelly.push((c.u - 1.5, c.x)); }
                        else { c.boost = 1.3; }
                    }
                }
            }
            if use_it && r.item > 0 {
                match r.item { 1 => r.cars[0].boost = 2., 2 => r.shield = 6., 3 => { r.throw = 1.0; r.flying.push((r.cars[0].u, r.cars[0].x, 0.0, -2.2)); }, _ => r.bombs.push((r.cars[0].u + 1., r.cars[0].x, 3.)) }
                r.item = 0;
                audio::play(audio::GO);
            }
            r.shield -= dt;
            for (i, c) in r.cars.iter_mut().enumerate() {
                if let Some(j) = r.jelly.iter().position(|&(u, x)| near(c.u, u).abs() < 0.4 && (c.x - x).abs() < 1.8 && c.y < 1.) {
                    r.jelly.remove(j);
                    if i > 0 || r.shield <= 0. { c.stun = 1.2; c.v *= 0.35; audio::play(audio::CRASH); }
                }
            }
            for b in &mut r.bombs { b.0 += 28. * dt; b.2 -= dt; }
            if let Some(j) = r.bombs.iter().position(|b| r.cars.iter().skip(1).any(|c| near(c.u, b.0).abs() < 0.7 && (c.x - b.1).abs() < 2.5)) {
                let (u, x, _) = r.bombs.remove(j);
                for c in r.cars.iter_mut().skip(1) {
                    if near(c.u, u).abs() < 2.5 && (c.x - x).abs() < 6. { c.stun = 1.5; c.v *= 0.2; c.y = 0.1; c.vy = 10.; }
                }
                r.booms.push((u, x, 0.7));
                audio::play(audio::CRASH);
            }
            r.bombs.retain(|b| b.2 > 0.);
            for b in &mut r.booms { b.2 -= dt; }
            r.booms.retain(|b| b.2 > 0.);
            // Animation lancer banane : perso se tourne, banane vole en arc
            r.throw = (r.throw - dt * 1.6).max(0.);
            let mut landed = vec![];
            for f in &mut r.flying {
                f.2 += dt * 2.2;
                if f.2 >= 1.0 {
                    landed.push((f.0 + f.3, f.1));
                }
            }
            r.flying.retain(|f| f.2 < 1.0);
            r.jelly.extend(landed);
            let place = 1 + r.cars.iter().skip(1).filter(|c| c.u > r.cars[0].u).count();
            if r.cars[0].u >= END && r.rank.is_none() { r.rank = Some(place); }
            let c0 = &r.cars[0];
            audio::engine(
                90. + 240. * (0.35 + 0.65 * (c0.v / 13.).fract()) * (c0.v / 8.).min(1.) + c0.v * 1.2,
                if c0.x.abs() > 8. { (c0.v / 40.).min(1.) } else if brake && c0.v > 25. { 0.4 } else { 0. },
            );

            let me = &r.cars[0];
            let (pos, fwd, right, _, _) = r.w.frame(me.u);
            let view = Mat4::from_cols(right.extend(0.), Vec4::Y, fwd.extend(0.), (pos + right * me.x + vec3(0., me.y * 0.7, 0.)).extend(1.));
            
            scene(&r.w, view.transform_point3(vec3(0., 4.7, -7.6)), view.transform_point3(vec3(r.steer * 0.8, 1.9, 6.)), (58. + me.v * 0.1).to_radians(), rot, sw, sh);
            for (i, c) in r.cars.iter().enumerate() {
                let (p, f, rt, _, _) = if i == 0 { (pos, fwd, right, 0., 0.) } else { r.w.frame(c.u) };
                if p.distance(pos) > 220. { continue; }
                let at = Mat4::from_cols(rt.extend(0.), Vec4::Y, f.extend(0.), (p + rt * c.x + vec3(0., c.y, 0.)).extend(1.));
                // Pendant le lancer, le pilote (kart) se tourne vers l'arriere
                let throw_yaw = if i == 0 && r.throw > 0. { (r.throw * 2.8).min(2.4) } else { 0. };
                draw_car(if i == 0 || p.distance(pos) < 22. { &c.m } else { &c.far }, at * Mat4::from_rotation_y(c.stun.max(0.) * 10.47 + if i == 0 { r.steer * 0.13 } else { 0. } + throw_yaw), c.spin, if i == 0 { r.steer * 0.35 } else { 0. }, c.y, c.v);
                if circuit == 8 {
                    stamp(&r.beam, at);
                    // Tache supplementaire au sol pour eclairer la route
                    let light_at = at * Mat4::from_translation(vec3(0., 0.02, 8.));
                    stamp(&r.beam, light_at);
                }
                let dust = c.x.abs() > 8. && c.v > 10.;
                if dust || c.boost > 0. || (c.v > 72. && rnd(0., 1.) < 0.3) {
                    for _ in 0..5 {
                        let q = p + rt * (c.x + rnd(-1.2, 1.2)) - f * rnd(2.8, 5.) + vec3(0., rnd(0.05, if dust { 1.3 } else { 0.35 }), 0.);
                        draw_cube(q, Vec3::splat(if dust { 0.3 } else { 0.07 }), None, if dust { rgb(0xa08a60) } else { rgb(0xffc040) });
                    }
                }
            }
            let spin = get_time() as f32 * 2.;
            let face = |p: Vec3| Mat4::from_cols(right.extend(0.), Vec4::Y, fwd.extend(0.), p.extend(1.));
            for k in 0..12 {
                if r.boxes[k] > 0. { continue; }
                let (p, _, rt, _, _) = r.w.frame([55., 130., 205., 265.][k / 3]);
                let o = p + rt * [-4., 0., 4.][k % 3] + vec3(0., 1.4 + spin.sin() * 0.2, 0.);
                                stamp(&r.gift, face(o - vec3(0., 1.3, 0.)));
            }
            for &(u, x) in &r.jelly {
                let (p, _, rt, _, _) = r.w.frame(u);
                stamp(&r.banana, face(p + rt * x));
            }
            // Bananes en vol (arc derriere le kart)
            for &(u0, x, prog, du) in &r.flying {
                let u = u0 + du * prog;
                let (p, f, rt, _, _) = r.w.frame(u);
                let h = (prog * std::f32::consts::PI).sin() * 2.8;
                // leger decalage lateral + rotation de la banane
                let pos = p + rt * x - f * (1.0 - prog) * 0.5 + vec3(0., 1.2 + h, 0.);
                let spin = Mat4::from_rotation_y(prog * 12.) * Mat4::from_rotation_x(prog * 6.);
                stamp(&r.banana, Mat4::from_cols(rt.extend(0.), Vec4::Y, f.extend(0.), pos.extend(1.)) * spin);
            }
            for &(u, x, _) in &r.bombs {
                let (p, _, rt, _, _) = r.w.frame(u);
                stamp(&r.bomb, face(p + rt * x));
            }
            for &(u, x, life) in &r.booms {
                let (p, _, rt, _, _) = r.w.frame(u);
                for k in 0..20 {
                    let (a, h) = (k as f32 * 2.4, k as f32 / 20.);
                    let dir = vec3(a.cos() * (1. - h * h).sqrt(), h, a.sin() * (1. - h * h).sqrt());
                    draw_sphere(p + rt * x + dir * (0.8 - life) * 11. + vec3(0., 1., 0.), life * 1.4, None, if k % 2 == 0 { rgb(0xff6a00) } else { rgb(0xffe14a) });
                }
            }
            if r.t < 4.8 {
                let (p, f, rt, _, _) = r.w.frame(r.cars[0].u);
                let o = p + f * 13. - rt * 2. + vec3(0., 6.6 + (r.t * 3.).sin() * 0.25 + (r.t - 3.8).max(0.) * 12., 0.);
                let at = Mat4::from_cols((-rt).extend(0.), Vec4::Y, (-f).extend(0.), o.extend(1.));
                stamp(&r.buddy[0], at);
                stamp(&r.buddy[1], at * Mat4::from_rotation_y(r.t * 25.));
                for k in 0..3 {
                    let col = if r.t >= 3. { 0x2bff5a } else if r.t >= k as f32 { [0xff2020, 0xff2020, 0xffa000][k] } else { 0x40282c };
                    draw_sphere(at.transform_point3(vec3(-4.2 + k as f32 * 1.1, 0., 0.3)), 0.47, None, rgb(col));
                }
            }
            if r.shield > 0. {
                let (p, _, rt, _, _) = r.w.frame(r.cars[0].u);
                for k in 0..10 {
                    let a = k as f32 * 0.628 + spin * 3.;
                    draw_cube(p + rt * r.cars[0].x + vec3(a.cos() * 2.3, 1.4 + (a * 2.).sin() * 0.6, a.sin() * 2.3), Vec3::splat(0.25), None, rgb(0x66ddff));
                }
            }
            if !r.w.fish.is_empty() {
                let now = get_time() as f32;
                for k in 0..36usize {
                    let (c, _, rt, _, _) = r.w.frame((116 + (k * 13) % 62) as f32);
                    let phase = now * (0.35 + (k % 5) as f32 * 0.07) + k as f32 * 1.7;
                    let mut at = c + rt * (phase.sin() * 22.) + vec3(0., 1.8 + (k % 4) as f32 * 1.3 + (now * 2. + k as f32).sin() * 0.3, 0.);
                    at.y = at.y.min(-1.3);
                    let dir = rt * phase.cos().signum();
                    let model = Mat4::from_cols(vec3(dir.z, 0., -dir.x).extend(0.), Vec4::Y, dir.extend(0.), at.extend(1.));
                    stamp(&r.w.fish[k % 4], model * Mat4::from_scale(Vec3::splat(0.7 + (k % 3) as f32 * 0.25)));
                }
                for car in &r.cars {
                    let (p, f, rt, _, _) = r.w.frame(car.u);
                    if p.y > -1.2 { continue; }
                    for k in 0..10usize {
                        let life = (now * 0.9 + k as f32 * 0.317).fract();
                        let at = p + rt * (car.x + ((k * 7) % 5) as f32 * 0.8 - 1.6) - f * (1.2 + (k % 3) as f32) + vec3(0., 0.5 + life * 4.5, 0.);
                        if at.y < -0.8 { stamp(&r.w.bubble[0], Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.12 + 0.2 * life))); }
                    }
                }
            }
            for m in &r.w.water { draw_mesh(m); }
            gl_use_default_material();
            flat(rot, sw, sh);
            let me = &r.cars[0];
            let shade = Color::new(0., 0., 0., 0.45);
            draw_circle(85. * s, 85. * s, 70. * s, Color::new(1., 1., 1., 0.85));
            if r.item > 0 {
                draw_texture_ex(&icons[r.item - 1], 30. * s, 30. * s, WHITE, DrawTextureParams { dest_size: Some(vec2(110., 110.) * s), ..Default::default() });
            }
            draw_texture_ex(&pilots[color], 165. * s, 15. * s, WHITE, DrawTextureParams { dest_size: Some(vec2(140., 140.) * s), ..Default::default() });
            let pos = r.rank.unwrap_or(place);
            let end = if lang == 0 { if pos == 1 { "er" } else { "e" } } else { ["st", "nd", "rd", "th"][(pos - 1).min(3)] };
            text(&format!("{}{}", pos, end), 36., 276., 115., BLACK);
            text(&format!("{}{}", pos, end), 30., 270., 115., rgb(0xffd21f));
            draw_rectangle((vw - 250.) * s, 10. * s, 240. * s, 105. * s, shade);
            text(&format!("{:02}/03", ((me.u / N as f32).floor() as i32 + 1).clamp(1, 3)), vw - 230., 65., 56., WHITE);
            text(&format!("{} {:.2}", ["TEMPS", "TIME"][lang], (r.t - 3.).max(0.)), vw - 230., 100., 26., WHITE);
            if me.v > 65. {
                for _ in 0..16 {
                    let a = rnd(0., TAU);
                    let (mid, d) = (vec2(vw, vh) / 2., vec2(a.cos(), a.sin() * 0.55) * vw);
                    let (p, q) = (mid + d * rnd(0.4, 0.5), mid + d * 0.62);
                    draw_line(p.x * s, p.y * s, q.x * s, q.y * s, 2. * s, Color::new(1., 1., 1., 0.22));
                }
            }
            draw_circle((vw - 115.) * s, (vh - 345.) * s, 82. * s, Color::new(1., 0.7, 0., if r.item > 0 { 0.95 } else { 0.25 }));
            if r.item > 0 { draw_texture_ex(&icons[r.item - 1], (vw - 180.) * s, (vh - 410.) * s, WHITE, DrawTextureParams { dest_size: Some(vec2(130., 130.) * s), ..Default::default() }); }
            draw_rectangle(60. * s, (vh - 150.) * s, 320. * s, 60. * s, shade);
            text("<", 75., vh - 105., 50., WHITE);
            text(">", 345., vh - 105., 50., WHITE);
            draw_circle((220. + r.steer * 130.) * s, (vh - 120.) * s, 62. * s, Color::new(1., 1., 1., 0.7));
            for (z, on, c, label) in [(gas_zone, gas, GREEN, ["GAZ", "GAS"][lang]), (brake_zone, brake, RED, ["FREIN", "BRAKE"][lang])] {
                draw_rectangle(z.x * s, z.y * s, z.w * s, z.h * s, Color::new(c.r, c.g, c.b, if on { 0.85 } else { 0.4 }));
                text(label, z.x + 45., z.y + z.h / 2. + 12., 40., WHITE);
            }
            if r.t < 4.3 {
                let k = if r.t < 3. { r.t as usize } else { 3 + lang };
                let wd = 660. * (1. + (0.25 - r.t.fract()).max(0.) * 2.5);
                draw_texture_ex(&art[k], (vw / 2. - wd / 2.) * s, (260. - wd / 8.) * s, WHITE, DrawTextureParams { dest_size: Some(vec2(wd, wd / 4.) * s), ..Default::default() });
            }
            let map = |p: Vec3| vec2(vw - 115. + p.x * 0.23, 205. + p.z * 0.23) * s;
            for (thick, col) in [(11., Color::new(0., 0., 0., 0.6)), (5., WHITE)] {
                for i in (0..N).step_by(4) {
                    let (a, b) = (map(r.w.p[i]), map(r.w.p[(i + 4) % N]));
                    draw_line(a.x, a.y, b.x, b.y, thick * s, col);
                }
            }
            for (i, car) in r.cars.iter().enumerate().rev() {
                let p = map(r.w.frame(car.u).0);
                draw_circle(p.x, p.y, if i == 0 { 10. } else { 7. } * s, BLACK);
                draw_circle(p.x, p.y, if i == 0 { 8. } else { 5. } * s, if i == 0 { rgb(0xffd21f) } else { colors[(color + i) % 8] });
            }
            quit = button("Menu", vw / 2. - 57., 5., 115., 45., false);
            if let Some(n) = r.rank {
                draw_texture_ex(&pilots[color], (vw / 2. - 125.) * s, 20. * s, WHITE, DrawTextureParams { dest_size: Some(vec2(250., 250.) * s), ..Default::default() });
                text(&format!("{} : P{}", ["Arrivée", "Finish"][lang], n), vw / 2. - 270., 300., 68., rgb(0xffd21f));
                quit |= button(["Rejouer", "Race again"][lang], vw / 2. - 100., 360., 200., 80., true);
            }
        } else {
            audio::engine(0., 0.);
            if bg.as_ref().map_or(true, |b| b.0 != circuit) { bg = Some((circuit, World::new(circuit))); }
            if let Some((_, w)) = bg.as_ref() {
                let (p, f, rt, _, _) = w.frame(4.);
                let t = get_time() as f32;
                // Orbite caméra et rotation véhicule dans le même sens (cohérent)
                let a = t * 0.28;
                let eye = p + (rt * a.cos() + f * a.sin()) * 8.2 + vec3(0., 2.6, 0.);
                let side_axis = (p - eye).cross(Vec3::Y).normalize();
                scene(w, eye, p - side_axis * 3.2 + vec3(0., 0.35, 0.), 46f32.to_radians(), rot, sw, sh);
                if preview.as_ref().map_or(true, |p| p.0 != (model, color)) { preview = Some(((model, color), car(model, color, &bodies, &white, true))); }
                // Spin du véhicule dans le même sens que l'orbite
                let spin = Mat4::from_rotation_y(-t * 0.28);
                let pos = Mat4::from_translation(p);
                if let Some((_, m)) = &preview { draw_car(m, pos * spin, 0., 0., 0., 0.); }
            }
            gl_use_default_material();
            flat(rot, sw, sh);
            for k in 0..40 { draw_rectangle(k as f32 * 22. * s, 0., 22. * s, sh, Color::new(0.02, 0.03, 0.08, 0.85 * (1. - k as f32 / 42.))); }
            let pic = |t: &Texture2D, x: f32, y: f32, w: f32, h: f32, c: Color| draw_texture_ex(t, x * s, y * s, c, DrawTextureParams { dest_size: Some(vec2(w * s, h * s)), ..Default::default() });
            let hit = |x: f32, y: f32, w: f32, h: f32| tap.map_or(false, |p| Rect::new(x, y, w, h).contains(p));
            let gold = rgb(0xffd21f);
            pic(&logo, 20., 8., 540., 135., WHITE);
            for (i, flag) in [&fr, &uk].into_iter().enumerate() {
                let x = vw - 240. + i as f32 * 115.;
                if lang == i { draw_rectangle((x - 6.) * s, 14. * s, 112. * s, 78. * s, gold); }
                pic(flag, x, 20., 100., 66., WHITE);
                if hit(x, 20., 100., 66.) { lang = i; }
            }
            for (i, name) in ["Noisette", "Rosie", "Sable", "Camo", "Plume", "Louka", "Roux", "Bambou"].iter().enumerate() {
                let x = 10. + i as f32 * 104.;
                draw_rectangle(x * s, 146. * s, 98. * s, 142. * s, if color == i { Color::new(0.8, 0.02, 0., 0.6) } else { Color::new(0., 0., 0., 0.55) });
                if color == i { draw_rectangle_lines(x * s, 146. * s, 98. * s, 142. * s, 8. * s, gold); }
                pic(&pilots[i], x + 2., 148., 94., 94., WHITE);
                text(name, x + 4., 282., 18., WHITE);
                if hit(x, 146., 98., 142.) { color = i; }
            }
            for (i, name) in [["Gland", "Acorn"], ["Sous-marin", "Submarine"], ["Comète", "Comet"], ["Foudre", "Bolt"]].iter().enumerate() {
                let x = 30. + i as f32 * 208.;
                draw_rectangle(x * s, 296. * s, 200. * s, 162. * s, if model == i { Color::new(0.8, 0.02, 0., 0.6) } else { Color::new(0., 0., 0., 0.55) });
                if model == i { draw_rectangle_lines(x * s, 296. * s, 200. * s, 162. * s, 8. * s, gold); }
                pic(&karts[i], x + 25., 286., 150., 150., WHITE);
                text(name[lang], x + 8., 449., 22., WHITE);
                for (k, v) in [[0.75, 0.8, 0.85], [0.65, 0.65, 0.75], [1.0, 0.55, 0.6], [0.8, 1.0, 1.0]][i].into_iter().enumerate() {
                    draw_rectangle((x + 128.) * s, (436. + k as f32 * 7.) * s, 66. * v * s, 5. * s, [rgb(0xff3b30), rgb(0x34d058), rgb(0xff9f0a)][k]);
                }
                if hit(x, 296., 200., 162.) { model = i; }
            }
            for (i, n) in [["Prairie Bonbon", "Candy Meadow"], ["Plage Corail", "Coral Beach"], ["Galaxie Néon", "Neon Galaxy"], ["Pic Glacé", "Frozen Peak"], ["Volcan Furieux", "Fury Volcano"], ["Désert de Sable", "Sand Desert"], ["Cité Futuriste", "Future City"], ["Ponton Lagon", "Lagoon Pier"], ["Ville de Nuit", "Night City"], ["Rainbow Road", "Rainbow Road"]].iter().enumerate() {
                let (x, y) = (30. + (i % 5) as f32 * 164., 468. + (i / 5) as f32 * 120.);
                pic(&maps[i], x, y, 158., 112., WHITE);
                draw_rectangle(x * s, (y + 86.) * s, 158. * s, 26. * s, Color::new(0., 0., 0., 0.65));
                text(n[lang], x + 6., y + 106., 17., WHITE);
                if circuit == i { draw_rectangle_lines(x * s, y * s, 158. * s, 112. * s, 10. * s, gold); }
                if hit(x, y, 158., 112.) { circuit = i; }
            }
            let sx = vw - 430.;
            let red = mix(rgb(0xb80000), rgb(0xff3b1f), (get_time() as f32 * 4.).sin() * 0.5 + 0.5);
            draw_triangle(vec2(sx, 695.) * s, vec2(sx + 30., 590.) * s, vec2(sx + 400., 590.) * s, red);
            draw_triangle(vec2(sx, 695.) * s, vec2(sx + 400., 590.) * s, vec2(sx + 370., 695.) * s, red);
            for k in 0..15 {
                let (a, b) = ((k % 3) as f32, (k / 3) as f32);
                draw_rectangle((sx + 40. - b * 3. + a * 16.) * s, (602. + b * 16.) * s, 16. * s, 16. * s, if k % 2 == 0 { WHITE } else { BLACK });
            }
            text(["COMMENCER", "START RACE"][lang], sx + 100., 655., 32., WHITE);
            pic(&flip_icon, vw - 100., 100., 80., 80., WHITE);
            if hit(vw - 100., 100., 80., 80.) { flip = -flip; }
            if hit(sx, 590., 400., 105.) {
                // Pilotes IA uniques, jamais le meme que le joueur
                let mut pilot_pool: Vec<usize> = (0..8usize).filter(|&p| p != color).collect();
                // melange simple
                for k in 0..pilot_pool.len() {
                    let j = (k * 5 + color * 3 + 2) % pilot_pool.len();
                    pilot_pool.swap(k, j);
                }
                let cars = (0..8usize).map(|i| {
                    let (m, c) = if i == 0 {
                        (model, color)
                    } else {
                        let pidx = pilot_pool[(i - 1) % pilot_pool.len()];
                        (i % 4, pidx)
                    };
                    Car {
                        u: if i == 0 { -9.4 } else { -(i as f32) * 1.2 },
                        x: if i % 5 == 0 { -4.5 } else { 4.5 },
                        v: 0.,
                        top: if i == 0 { [92., 90., 98., 93.][model] } else { [92., 90., 98., 93.][m] * (1.04 - i as f32 * 0.012) },
                        lane: [-4., 3., 0., 4., -2., 2., -3., 1.][i],
                        spin: 0., boost: 0., stun: 0., y: 0., vy: 0.,
                        m: car(m, c, &bodies, &white, true),
                        far: car(m, c, &bodies, &white, false),
                    }
                }).collect();
                race = bg.take().map(|(_, w)| Race { w, cars, t: 0., steer: 0., rank: None, item: 0, shield: 0., boxes: [0.; 12], jelly: vec![], gift: card(&load(include_bytes!("../assets/it4.png")), 2.6), bombs: vec![], booms: vec![], banana: card(&icons[2], 2.3), bomb: card(&icons[3], 2.5), buddy: mascot(&livery), beam: headlights(&livery), throw: 0., flying: vec![] });
            }
        }
        if quit { race = None; }
        next_frame().await;
    }
}
