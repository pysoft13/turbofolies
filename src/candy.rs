// Prairie Bonbon : le pays des sucreries (gâteaux géants, cupcakes, sucettes, arches)
use super::*;

// cases de l'atlas candy.png (4 x 4)
const PLAIN: usize = 0;
const CANE: usize = 2;
const DOTS: usize = 3;
const DOTS_BLUE: usize = 4;
const SWIRL: usize = 5;
const RAINBOW: usize = 6;
const SPRINKLE: usize = 7;
const WAFFLE: usize = 8;
const CAKE: usize = 9;
const SUGAR: usize = 10;
const DOTS_LILAC: usize = 12;
const CANE_GREEN: usize = 13;
const CHECKER: usize = 14;
const CANE_PINK: usize = 15;

const CANDY: [u32; 6] = [0xff3b7d, 0xffc21f, 0x2fd0ee, 0x9b6cff, 0x45d66a, 0xff8526];
// rayures diagonales : nombre entier de périodes, donc raccords invisibles
const PERIOD: f32 = 0.35;

fn cell(c: usize, u: f32, v: f32) -> Vec2 {
    (vec2((c % 4) as f32, (c / 4) as f32) * 256. + vec2(6. + u * 244., 6. + v * 244.)) / 1024.
}
fn noise(k: usize) -> f32 { ((k as f32 * 12.9898).sin() * 43758.547).fract().abs() }
fn ring(u: f32, r: f32, y: f32) -> Vec3 { vec3((u * TAU).cos() * r, y, (u * TAU).sin() * r) }

fn face(m: &mut Mesh, p: [Vec3; 4], n: [Vec3; 4], uv: [Vec2; 4], col: Color, gloss: f32) {
    let k = m.vertices.len();
    quad(m, p, col);
    for (j, v) in m.vertices[k..].iter_mut().enumerate() { v.normal = n[j].extend(gloss); v.uv = uv[j]; }
}

// surface lisse : u fait le tour, v monte ; normales tournées vers l'extérieur
fn surf(m: &mut Mesh, (nu, nv): (usize, usize), (tile, reps): (usize, usize), col: Color, gloss: f32, f: impl Fn(f32, f32) -> Vec3) {
    let normal = |u: f32, v: f32| {
        let v = v.clamp(0.03, 0.97);
        (f(u, v + 0.02) - f(u, v - 0.02)).cross(f(u + 0.02, v) - f(u - 0.02, v)).normalize_or_zero()
    };
    let per = (nu / reps).max(1);
    for j in 0..nv {
        for i in 0..nu {
            let (u0, u1) = (i as f32 / nu as f32, (i + 1) as f32 / nu as f32);
            let (v0, v1) = (j as f32 / nv as f32, (j + 1) as f32 / nv as f32);
            let (a, b) = ((i % per) as f32 / per as f32, (i % per + 1) as f32 / per as f32);
            face(m, [f(u0, v0), f(u1, v0), f(u1, v1), f(u0, v1)],
                [normal(u0, v0), normal(u1, v0), normal(u1, v1), normal(u0, v1)],
                [cell(tile, a, 1. - v0), cell(tile, b, 1. - v0), cell(tile, b, 1. - v1), cell(tile, a, 1. - v1)], col, gloss);
        }
    }
}

fn orb(m: &mut Mesh, c: Vec3, r: Vec3, n: (usize, usize), tile: usize, col: Color, gloss: f32) {
    surf(m, n, (tile, 1), col, gloss, |u, v| {
        let b = (v - 0.5) * PI;
        c + vec3((u * TAU).cos() * b.cos(), b.sin(), (u * TAU).sin() * b.cos()) * r
    });
}

// tuyau rayé le long d'une ligne brisée située dans le plan perpendiculaire à `side`
fn pipe(m: &mut Mesh, pts: &[Vec3], side: Vec3, r: f32, sides: usize, tile: usize, col: Color) {
    let frame = |i: usize| {
        let t = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize();
        let a = t.cross(side).normalize();
        (a, t.cross(a))
    };
    for i in 0..pts.len() - 1 {
        let (f0, f1) = (frame(i), frame(i + 1));
        for k in 0..sides {
            let n = |f: (Vec3, Vec3), k: usize| { let a = k as f32 / sides as f32 * TAU; f.0 * a.cos() + f.1 * a.sin() };
            let ns = [n(f0, k), n(f0, k + 1), n(f1, k + 1), n(f1, k)];
            let (u0, u1) = (k as f32 / sides as f32 * 2. * PERIOD, (k + 1) as f32 / sides as f32 * 2. * PERIOD);
            face(m, [pts[i] + ns[0] * r, pts[i] + ns[1] * r, pts[i + 1] + ns[2] * r, pts[i + 1] + ns[3] * r], ns,
                [cell(tile, u0, PERIOD), cell(tile, u1, PERIOD), cell(tile, u1, 0.), cell(tile, u0, 0.)], col, 0.8);
        }
    }
}

// grande sucette plate à spirale
fn lolly(m: &mut Mesh, base: Vec3, look: Vec3, h: f32, r: f32, tile: usize, rim: Color) {
    let (up, side) = (Vec3::Y, Vec3::Y.cross(look).normalize());
    pipe(m, &[base, base + up * h], side, r * 0.1, 6, PLAIN, rgb(0xfffaf4));
    let c = base + up * (h + r * 0.85);
    let dir = |k: usize| { let a = k as f32 / 16. * TAU; side * a.cos() + up * a.sin() };
    for s in [-1.0f32, 1.0] {
        let o = c + look * (s * r * 0.14);
        let uv = |k: usize| { let a = k as f32 / 16. * TAU; cell(tile, 0.5 + a.cos() * 0.5, 0.5 - a.sin() * 0.5) };
        for k in 0..16 {
            face(m, [o, o + dir(k) * r, o + dir(k + 1) * r, o + dir(k + 1) * r], [look * s; 4], [cell(tile, 0.5, 0.5), uv(k), uv(k + 1), uv(k + 1)], WHITE, 0.6);
        }
    }
    let t = look * (r * 0.14);
    for k in 0..16 {
        let (a, b) = (dir(k), dir(k + 1));
        face(m, [c + a * r - t, c + b * r - t, c + b * r + t, c + a * r + t], [a, b, b, a], [cell(PLAIN, 0.5, 0.5); 4], rim, 0.6);
    }
}

// canne en sucre d'orge, crosse tournée vers `dir`
fn cane(m: &mut Mesh, base: Vec3, dir: Vec3, h: f32, r: f32, tile: usize) {
    let hook = h * 0.17;
    let mut pts: Vec<Vec3> = (0..5).map(|k| base + Vec3::Y * (h * 0.75 * k as f32 / 4.)).collect();
    for k in 1..=8 {
        let a = PI - k as f32 / 8. * PI;
        pts.push(base + Vec3::Y * (h * 0.75 + a.sin() * hook) + dir * (hook * (1. + a.cos())));
    }
    pts.push(base + Vec3::Y * (h * 0.64) + dir * (hook * 2.));
    pipe(m, &pts, dir.cross(Vec3::Y), r, 8, tile, WHITE);
    for p in [pts[pts.len() - 1]] { orb(m, p, Vec3::splat(r * 1.02), (8, 5), PLAIN, rgb(0xee1f3c), 0.8); }
}

fn cherry(m: &mut Mesh, c: Vec3, r: f32) {
    orb(m, c, Vec3::splat(r), (10, 6), PLAIN, rgb(0xd60b32), 1.2);
    pipe(m, &[c + vec3(0., r * 0.8, 0.), c + vec3(r * 0.3, r * 1.7, 0.), c + vec3(r, r * 2.3, 0.)], Vec3::Z, r * 0.11, 5, PLAIN, rgb(0x5a3318));
}

fn cupcake(m: &mut Mesh, base: Vec3, s: f32, paper: usize, icing: u32) {
    let r = s * 0.36;
    // caissette plissée
    let p = |i: usize, t: f32| base + ring(i as f32 / 24., r * (0.74 + 0.28 * t) * if i % 2 == 0 { 1.05 } else { 0.94 }, s * 0.4 * t);
    for i in 0..24 {
        let n = Vec3::Y.cross(p(i + 1, 0.5) - p(i, 0.5)).normalize();
        let (a, b) = ((i % 6) as f32 / 6., (i % 6 + 1) as f32 / 6.);
        face(m, [p(i, 0.), p(i + 1, 0.), p(i + 1, 1.), p(i, 1.)], [n; 4], [cell(paper, a, 1.), cell(paper, b, 1.), cell(paper, b, 0.), cell(paper, a, 0.)], WHITE, 0.25);
    }
    // glaçage en spirale
    let white = icing == 0xfff6f4;
    surf(m, if s > 9. { (20, 12) } else { (15, 9) }, (if white { SPRINKLE } else { PLAIN }, 5), rgb(icing), 0.35, |u, v| {
        let swell = 0.86 + 0.2 * (v * PI * 3. + 0.5).sin().abs();
        let ridge = 1. + 0.12 * (u * TAU * 5. + v * 11.).sin();
        base + ring(u, r * 1.14 * (1. - v).max(0.).powf(0.62) * swell * ridge, s * 0.38 + v * s * 0.5)
    });
    cherry(m, base + vec3(0., s * 0.88 + r * 0.12, 0.), r * 0.24);
}

fn gumdrop(m: &mut Mesh, base: Vec3, r: f32, col: u32) {
    surf(m, (10, 5), (SUGAR, 2), rgb(col), 0.8, |u, v| {
        let a = v * PI / 2.;
        base + ring(u, r * a.cos().max(0.).powf(0.7), r * 1.25 * a.sin())
    });
}

fn icecream(m: &mut Mesh, base: Vec3, s: f32, k: usize) {
    surf(m, (14, 1), (WAFFLE, 2), WHITE, 0.2, |u, v| base + ring(u, s * (0.015 + 0.2 * v), s * 0.5 * v));
    let flavours = [0xff8fbf, 0xfff0c8, 0x8fe3c0, 0x9a5c36, 0xc49bff];
    // le cornet est planté dans une boule de gomme
    gumdrop(m, base, s * 0.17, CANDY[(k + 2) % 6]);
    for (j, (y, r, x)) in [(0.55, 0.23, 0.), (0.73, 0.19, 0.03), (0.88, 0.14, -0.02)].into_iter().enumerate() {
        orb(m, base + vec3(x * s, y * s, 0.), vec3(r, r * 0.85, r) * s, (12, 8), if j == 1 { SPRINKLE } else { PLAIN }, rgb(flavours[(k + j) % 5]), 0.5);
    }
    cherry(m, base + vec3(-0.02 * s, s * 1.03, 0.), s * 0.055);
}

fn donut(m: &mut Mesh, c: Vec3, look: Vec3, big: f32, thick: f32, icing: u32) {
    let side = Vec3::Y.cross(look).normalize();
    for (tile, col, r, from, to, nv) in [(PLAIN, rgb(0xe3a255), thick, 0.0f32, 1.0f32, 8), (SPRINKLE, rgb(icing), thick * 1.09, 0.03, 0.47, 5)] {
        let pt = |i: usize, j: usize| {
            let (a, b) = (i as f32 / 18. * TAU, (from + (to - from) * j as f32 / nv as f32) * TAU);
            let out = side * a.cos() + Vec3::Y * a.sin();
            let n = out * b.cos() + look * b.sin();
            (c + out * big + n * r, n)
        };
        for i in 0..18 {
            for j in 0..nv {
                let v = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                let (a, b) = ((i % 3) as f32 / 3., (i % 3 + 1) as f32 / 3.);
                let (d, e) = (j as f32 / nv as f32, (j + 1) as f32 / nv as f32);
                face(m, v.map(|v| v.0), v.map(|v| v.1), [cell(tile, a, d), cell(tile, b, d), cell(tile, b, e), cell(tile, a, e)], col, 0.6);
            }
        }
    }
}

// montagne : pièce montée rayée, nappage, perles de sucre et chantilly
fn cake(m: &mut Mesh, base: Vec3, r: f32, k: usize) {
    let mut y = 0.;
    for (tier, (wide, high)) in [(1.0, 0.42), (0.7, 0.34), (0.44, 0.28)].into_iter().enumerate() {
        let (rad, h) = (r * wide, r * high);
        surf(m, (24, 1), (CAKE, 6), if (tier + k) % 2 == 0 { WHITE } else { rgb(0xffd9ec) }, 0.2, |u, v| base + ring(u, rad * (1. - v * 0.06), y + v * h));
        y += h;
        let top = |i: usize| base + ring(i as f32 / 24., rad * 0.94, y);
        for i in 0..24 {
            face(m, [base + vec3(0., y, 0.), top(i), top(i + 1), top(i + 1)], [Vec3::Y; 4], [cell(SPRINKLE, 0.5, 0.5), cell(SPRINKLE, 0., 0.), cell(SPRINKLE, 1., 0.), cell(SPRINKLE, 1., 0.)], rgb(0xfff6f4), 0.2);
        }
        if tier == 0 {
            for i in 0..9 { orb(m, base + ring(i as f32 / 9., rad * 0.86, y + r * 0.04), Vec3::splat(r * 0.085), (8, 5), SUGAR, rgb(CANDY[(i + k) % 6]), 1.0); }
        }
    }
    surf(m, (18, 8), (PLAIN, 1), rgb(0xfff6f4), 0.3, |u, v| {
        let ridge = 1. + 0.13 * (u * TAU * 6. + v * 9.).sin();
        base + ring(u, r * 0.36 * (1. - v).max(0.).powf(0.6) * ridge, y + v * r * 0.34)
    });
    cherry(m, base + vec3(0., y + r * 0.37, 0.), r * 0.11);
}

pub fn land(w: &mut World) {
    let atlas = load(include_bytes!("../assets/candy.png"));
    let icing = load(include_bytes!("../assets/icing.png"));
    // sol en glaçage fraise
    let mut g = mesh(&icing);
    for x in -12..12 {
        for z in -12..12 {
            let (x, z) = (x as f32 * 60., z as f32 * 60.);
            quad(&mut g, [vec3(x, -0.15, z), vec3(x + 60., -0.15, z), vec3(x + 60., -0.15, z + 60.), vec3(x, -0.15, z + 60.)], WHITE);
        }
    }
    for v in &mut g.vertices { v.uv = vec2(v.position.x, v.position.z) / 14.; v.normal = vec4(0., 1., 0., 0.); }
    w.meshes.push(g);

    let path = w.p.clone();
    let clear = |at: Vec3, r: f32| path.iter().all(|q| vec2(q.x - at.x, q.z - at.z).length() > r);

    // montagnes-gâteaux, visibles de partout
    let mut far = mesh(&atlas);
    cake(&mut far, vec3(0., -0.2, 0.), 58., 1);
    for k in 0..9 {
        let i = k * 33 + 12;
        let side = if k % 2 == 0 { 1. } else { -1. };
        let at = w.edge(i, side * (80. + noise(k + 3) * 35.), -0.2);
        let r = 16. + noise(k + 11) * 9.;
        if clear(at, r + 32.) { cake(&mut far, at, r, k); }
    }
    w.back = split(far);

    let mut decor = vec![];
    for chunk in 0..20 {
        let mut m = mesh(&atlas);
        for i in chunk * 15..chunk * 15 + 15 {
            let j = i + 1;
            let stand = stands(i);
            let right = w.edge(i, 1., 0.) - w.edge(i, 0., 0.);
            let ahead = w.tan(i);
            for (s, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                // bordure en sucre d'orge, bombée
                for part in 0..5 {
                    let (a, b) = (part as f32 / 5. * PI, (part + 1) as f32 / 5. * PI);
                    let p = |k: usize, f: f32| w.edge(k, side * 10.25 + 0.8 * f.cos(), 0.01 + 0.45 * f.sin());
                    let n = |f: f32| (right * (f.cos() / 0.8) + Vec3::Y * (f.sin() / 0.45)).normalize();
                    let uv = |f: f32, v: f32| cell(CANE, f / PI * PERIOD, v * 2. * PERIOD);
                    face(&mut m, [p(i, a), p(j, a), p(j, b), p(i, b)], [n(a), n(a), n(b), n(b)], [uv(a, 1.), uv(a, 0.), uv(b, 0.), uv(b, 1.)], WHITE, 0.7);
                }
                let key = i * 2 + s;
                let h = noise(key);
                // bonbons sur l'accotement
                if i % 8 == 0 { gumdrop(&mut m, w.edge(i, side * 13.4, 0.), 0.65, CANDY[(i / 8 + s) % 6]); }
                if i % 16 == 4 { lolly(&mut m, w.edge(i, side * 13.6, 0.), -ahead, 1.6, 0.75, if (i / 16 + s) % 2 == 0 { SWIRL } else { RAINBOW }, rgb(0xfff0f6)); }

                // géants juste derrière le muret
                let inner = if stand && side < 0. { 100. } else { 19. + h * 6. };
                let at = w.edge(i, side * inner, -0.15);
                let toward = -right * side;
                let look = (toward * 0.6 - ahead * 0.8).normalize();
                if i % 6 == 2 && inner < 50. && clear(at, 17.5) {
                    let tint = CANDY[(i / 6 + s * 3) % 6];
                    match (i / 6 + s * 2) % 5 {
                        0 => lolly(&mut m, at, look, 7. + h * 3., 2.9 + h, if i % 12 == 2 { SWIRL } else { RAINBOW }, rgb(tint)),
                        1 => cane(&mut m, at, toward, 10. + h * 3., 0.6, [CANE, CANE_GREEN, CANE_PINK][(i / 6 + s) % 3]),
                        2 => cupcake(&mut m, at, 8.5 + h * 2.5, [DOTS, DOTS_BLUE, DOTS_LILAC][(i / 6) % 3], [0xfff6f4, 0xff9fc9, 0x9fe8d0][(i / 6 + s) % 3]),
                        3 => {
                            donut(&mut m, at + vec3(0., 4., 0.), look, 2.8, 1.25, [0xff7ab5, 0xfff6f4, 0x8fe3ff][(i / 6) % 3]);
                            gumdrop(&mut m, at + toward * 0.6, 1.6, tint);
                        }
                        _ => icecream(&mut m, at, 10. + h * 3., i / 6 + s),
                    }
                }
                // très grands, au deuxième plan
                let h = noise(key + 700);
                let mid = if stand && side < 0. { 42. + h * 12. } else { 33. + h * 17. };
                let at = w.edge(i, side * mid, -0.15);
                if i % 10 == 5 && clear(at, 27.) {
                    match (i / 10 + s) % 4 {
                        0 | 2 => cupcake(&mut m, at, 13. + h * 6., [DOTS, DOTS_BLUE, DOTS, DOTS_LILAC][(i / 10) % 4], [0xfff6f4, 0xffb3d6, 0xfff6f4, 0x8a5230][(i / 10 + s * 2) % 4]),
                        1 => lolly(&mut m, at, look, 12. + h * 5., 4. + h * 1.5, if s == 0 { RAINBOW } else { SWIRL }, rgb(CANDY[(i / 10) % 6])),
                        _ => icecream(&mut m, at, 14. + h * 4., i / 10),
                    }
                }
                // collines de boules de gomme
                let at = w.edge(i, side * (52. + noise(key + 90) * 16.), -0.3);
                if i % 14 == 9 && clear(at, 40.) {
                    for (k, (x, z, r)) in [(0., 0., 7.5), (8., 3., 4.5), (-6.5, -4., 5.)].into_iter().enumerate() {
                        gumdrop(&mut m, at + vec3(x, 0., z), r, CANDY[(i / 14 + s + k * 2) % 6]);
                    }
                }
            }
        }
        decor.extend(split(m));
    }
    // arches de friandises au-dessus de la piste
    for i in [56, 128, 224] {
        let mut m = mesh(&atlas);
        let (right, ahead) = (w.edge(i, 1., 0.) - w.edge(i, 0., 0.), w.tan(i));
        for x in [-12.8f32, 12.8] {
            let pts: Vec<Vec3> = (0..5).map(|k| w.edge(i, x, k as f32 * 2.25)).collect();
            pipe(&mut m, &pts, ahead, 0.95, 10, CANE, WHITE);
        }
        let arc = |k: usize| { let a = k as f32 / 20. * PI; w.edge(i, -12.8 * a.cos(), 9. + 5.2 * a.sin()) };
        let pts: Vec<Vec3> = (0..=20).map(arc).collect();
        pipe(&mut m, &pts, ahead, 0.95, 10, CANE, WHITE);
        for k in (0..=20).step_by(2) { orb(&mut m, arc(k), Vec3::splat(1.3), (10, 7), [DOTS, DOTS_BLUE, DOTS_LILAC][(k / 2) % 3], WHITE, 0.9); }
        let b = |x: f32, y: f32| w.edge(i, x, y);
        for k in 0..10 {
            let (x0, x1) = (-10.5 + k as f32 * 2.1, -10.5 + (k + 1) as f32 * 2.1);
            let (u0, u1) = ((k % 4) as f32 / 4., (k % 4 + 1) as f32 / 4.);
            face(&mut m, [b(x0, 8.4), b(x1, 8.4), b(x1, 11.), b(x0, 11.)], [-ahead; 4], [cell(CHECKER, u0, 1.), cell(CHECKER, u1, 1.), cell(CHECKER, u1, 0.), cell(CHECKER, u0, 0.)], WHITE, 3.);
        }
        cupcake(&mut m, w.edge(i, 0., 14.6), 4.5, DOTS, 0xfff6f4);
        for x in [-6.5f32, 6.5] { lolly(&mut m, w.edge(i, x, 13.2) - right * 0., -ahead, 1.2, 1.7, RAINBOW, WHITE); }
        decor.extend(split(m));
    }
    // poteaux en sucre d'orge du portique de départ
    let mut m = mesh(&atlas);
    for x in [-15.9f32, 15.9] {
        let pts: Vec<Vec3> = (0..5).map(|k| w.edge(1, x, k as f32 * 2.3)).collect();
        pipe(&mut m, &pts, w.tan(1), 0.7, 10, CANE, WHITE);
        orb(&mut m, w.edge(1, x, 10.2), Vec3::splat(1.3), (12, 8), DOTS, WHITE, 0.9);
    }
    decor.extend(split(m));
    w.meshes.extend(decor);
}
