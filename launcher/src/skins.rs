//! Offline skins and capes: a PNG the player picks for an offline name, kept in the launcher's
//! `skins/` folder, with its model (classic arms or slim). The game gets them in
//! `HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL` and `HORIZON_OFFLINE_CAPE` when that
//! name plays, and draws them on the local player (`skins::offline_skin`, `skins::offline_cape`).
//!
//! Skins are the layout every Java Edition skin uses: 64×64, or the older 64×32 (whose left arm
//! and leg are the right ones mirrored). Capes are 64×32 (or the older 22×17).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SKIN_ENV: &str = "HORIZON_OFFLINE_SKIN";
pub const MODEL_ENV: &str = "HORIZON_OFFLINE_SKIN_MODEL";
pub const CAPE_ENV: &str = "HORIZON_OFFLINE_CAPE";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    /// Four-pixel arms ("Steve").
    #[default]
    Classic,
    /// Three-pixel arms ("Alex").
    Slim,
}

impl Model {
    pub fn name(self) -> &'static str {
        match self {
            Model::Classic => "classic",
            Model::Slim => "slim",
        }
    }
}

/// What an offline name wears.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    #[serde(default)]
    pub model: Model,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skin: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cape: bool,
}

/// Where an offline name's files are: `skins/<name>.png` and `skins/<name>.cape.png`, the name
/// in lowercase (offline names are kept once in any case).
pub fn files(dir: &Path, name: &str) -> (PathBuf, PathBuf) {
    let key = name.to_ascii_lowercase();
    (
        dir.join(format!("{key}.png")),
        dir.join(format!("{key}.cape.png")),
    )
}

pub fn dir() -> PathBuf {
    crate::backend::data_dir().join("skins")
}

fn decode(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map(|i| i.to_rgba8())
        .map_err(|_| "That isn't a PNG picture.".to_string())
}

/// A skin's picture, if it is one: 64×64 or 64×32.
pub fn read_skin(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let png = decode(bytes)?;
    match png.dimensions() {
        (64, 64) | (64, 32) => Ok(png),
        (w, h) => Err(format!(
            "A skin is 64×64 (or the older 64×32) pixels; this one is {w}×{h}."
        )),
    }
}

/// A cape's picture, if it is one: 64×32 or 22×17.
pub fn read_cape(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    let png = decode(bytes)?;
    match png.dimensions() {
        (64, 32) | (22, 17) => Ok(png),
        (w, h) => Err(format!(
            "A cape is 64×32 (or the older 22×17) pixels; this one is {w}×{h}."
        )),
    }
}

/// A part of the skin copied to the front view: from (x, y), its size, to (x, y), mirrored.
type Part = (u32, u32, u32, u32, u32, u32, bool);

/// The front of the player, 16×32 texels: head, body, arms and legs, each with its outer layer
/// over it (64×64 skins have one for every part; 64×32 only for the head).
pub fn front(skin: &image::RgbaImage, model: Model) -> Vec<[u8; 4]> {
    let w = 16usize;
    let mut out = vec![[0u8; 4]; w * 32];
    let modern = skin.height() == 64;
    let arm = if model == Model::Slim { 3 } else { 4 };
    let mut base: Vec<Part> = vec![
        (8, 8, 8, 8, 4, 0, false),            // head
        (20, 20, 8, 12, 4, 8, false),         // body
        (44, 20, arm, 12, 4 - arm, 8, false), // right arm, on the viewer's left
        (4, 20, 4, 12, 4, 20, false),         // right leg
    ];
    let mut outer: Vec<Part> = vec![(40, 8, 8, 8, 4, 0, false)];
    if modern {
        base.extend([
            (36, 52, arm, 12, 12, 8, false),
            (20, 52, 4, 12, 8, 20, false),
        ]);
        outer.extend([
            (20, 36, 8, 12, 4, 8, false),
            (44, 36, arm, 12, 4 - arm, 8, false),
            (52, 52, arm, 12, 12, 8, false),
            (4, 36, 4, 12, 4, 20, false),
            (4, 52, 4, 12, 8, 20, false),
        ]);
    } else {
        base.extend([(44, 20, arm, 12, 12, 8, true), (4, 20, 4, 12, 8, 20, true)]);
    }
    for (layer, parts) in [base, outer].into_iter().enumerate() {
        for (fx, fy, pw, ph, tx, ty, mirrored) in parts {
            for dy in 0..ph {
                for dx in 0..pw {
                    let sx = if mirrored { fx + pw - 1 - dx } else { fx + dx };
                    let c = skin.get_pixel(sx, fy + dy).0;
                    // The base layer is opaque in game; the outer one shows where it is drawn.
                    if layer == 0 || c[3] > 0 {
                        out[(ty + dy) as usize * w + (tx + dx) as usize] = [c[0], c[1], c[2], 255];
                    }
                }
            }
        }
    }
    out
}

/// The player in 3D, turned `yaw` radians and tilted a little: each body part's visible faces,
/// drawn far to near with the skin's own texels, the cape behind the body when there is one.
/// Returns the picture and its size, like [`front`].
/// Renders the skin (and cape) as a 3D figure turned by `yaw` radians, using
/// skinview3d's box geometry and UV layout (bs-community/skinview3d, MIT).
pub fn turn(
    skin: &image::RgbaImage,
    cape: Option<&image::RgbaImage>,
    model: Model,
    yaw: f32,
    pitch: f32,
) -> (Vec<[u8; 4]>, u32, u32) {
    /// Pixels per skin unit before the 2×2 averaging.
    const SCALE: f32 = 14.;
    const DIST: f32 = 48.;
    let skin = modern(skin);
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();

    // Yaw around the player, then the slight top-down camera tilt.
    let rotate = |p: [f32; 3]| -> [f32; 3] {
        let xr = p[0] * cy + p[2] * sy;
        let zr = -p[0] * sy + p[2] * cy;
        [xr, p[1] * cp - zr * sp, p[1] * sp + zr * cp]
    };
    let project = |p: [f32; 3]| -> [f32; 3] {
        let r = rotate(p);
        let persp = DIST / (DIST - r[2]);
        [r[0] * SCALE * persp, -r[1] * SCALE * persp, r[2]]
    };
    let light = [0.35f32, 0.75, 0.56];
    let shade_of = |n: [f32; 3]| -> f32 {
        let r = rotate(n);
        let dot = (r[0] * light[0] + r[1] * light[1] + r[2] * light[2]).max(0.);
        (0.58 + 0.48 * dot).min(1.12)
    };

    struct Tri {
        /// Screen x, y and depth toward the camera.
        p: [[f32; 3]; 3],
        uv: [[f32; 2]; 3],
        shade: f32,
        cape: bool,
    }
    let mut tris: Vec<Tri> = Vec::new();
    let mut add_box = |center: [f32; 3],
                       size: [f32; 3],
                       uv: (f32, f32),
                       tex: (f32, f32, f32),
                       cape: bool,
                       tilt: f32| {
        let [w, h, d] = size;
        let (u, v) = uv;
        let (tw, th, td) = tex;
        let (x0, y0, z0) = (-w / 2., -h / 2., -d / 2.);
        let (x1, y1, z1) = (w / 2., h / 2., d / 2.);
        let (st, ct) = tilt.sin_cos();
        let place = |p: [f32; 3]| -> [f32; 3] {
            [
                center[0] + p[0],
                center[1] + p[1] * ct - p[2] * st,
                center[2] + p[1] * st + p[2] * ct,
            ]
        };
        let turn_n =
            |n: [f32; 3]| -> [f32; 3] { [n[0], n[1] * ct - n[2] * st, n[1] * st + n[2] * ct] };
        // Each face: top-left, top-right, bottom-right, bottom-left in UV order, plus its normal.
        let faces: [([[f32; 3]; 4], [[f32; 2]; 4], [f32; 3]); 6] = [
            (
                [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1]],
                [
                    [u + td, v + td],
                    [u + td + tw, v + td],
                    [u + td + tw, v + td + th],
                    [u + td, v + td + th],
                ],
                [0., 0., 1.],
            ),
            (
                [[x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0]],
                [
                    [u + 2. * td + tw, v + td],
                    [u + 2. * td + 2. * tw, v + td],
                    [u + 2. * td + 2. * tw, v + td + th],
                    [u + 2. * td + tw, v + td + th],
                ],
                [0., 0., -1.],
            ),
            (
                [[x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1]],
                [
                    [u + tw + td, v + td],
                    [u + tw + 2. * td, v + td],
                    [u + tw + 2. * td, v + td + th],
                    [u + tw + td, v + td + th],
                ],
                [1., 0., 0.],
            ),
            (
                [[x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [x0, y0, z0]],
                [
                    [u, v + td],
                    [u + td, v + td],
                    [u + td, v + td + th],
                    [u, v + td + th],
                ],
                [-1., 0., 0.],
            ),
            (
                [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
                [
                    [u + td, v],
                    [u + td + tw, v],
                    [u + td + tw, v + td],
                    [u + td, v + td],
                ],
                [0., 1., 0.],
            ),
            (
                [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]],
                [
                    [u + td + tw, v],
                    [u + 2. * td + tw, v],
                    [u + 2. * td + tw, v + td],
                    [u + td + tw, v + td],
                ],
                [0., -1., 0.],
            ),
        ];
        for (corners, uvs, normal) in faces {
            let shade = shade_of(turn_n(normal));
            let p = corners.map(|c| project(place(c)));
            for (a, b, c) in [(0, 1, 2), (0, 2, 3)] {
                tris.push(Tri {
                    p: [p[a], p[b], p[c]],
                    uv: [uvs[a], uvs[b], uvs[c]],
                    shade,
                    cape,
                });
            }
        }
    };
    let arm = if model == Model::Slim { 3. } else { 4. };
    // Head (inner and hat), body (inner and jacket), arms and legs.
    add_box(
        [0., 12., 0.],
        [8., 8., 8.],
        (0., 0.),
        (8., 8., 8.),
        false,
        0.,
    );
    add_box(
        [0., 12., 0.],
        [9., 9., 9.],
        (32., 0.),
        (8., 8., 8.),
        false,
        0.,
    );
    add_box(
        [0., 2., 0.],
        [8., 12., 4.],
        (16., 16.),
        (8., 12., 4.),
        false,
        0.,
    );
    add_box(
        [0., 2., 0.],
        [8.5, 12.5, 4.5],
        (16., 32.),
        (8., 12., 4.),
        false,
        0.,
    );
    let pivot = if model == Model::Slim { 0.5 } else { 1. };
    add_box(
        [-5. - pivot, 2., 0.],
        [arm, 12., 4.],
        (40., 16.),
        (arm, 12., 4.),
        false,
        0.,
    );
    add_box(
        [-5. - pivot, 2., 0.],
        [arm + 0.5, 12.5, 4.5],
        (40., 32.),
        (arm, 12., 4.),
        false,
        0.,
    );
    add_box(
        [5. + pivot, 2., 0.],
        [arm, 12., 4.],
        (32., 48.),
        (arm, 12., 4.),
        false,
        0.,
    );
    add_box(
        [5. + pivot, 2., 0.],
        [arm + 0.5, 12.5, 4.5],
        (48., 48.),
        (arm, 12., 4.),
        false,
        0.,
    );
    add_box(
        [-1.9, -10., -0.1],
        [4., 12., 4.],
        (0., 16.),
        (4., 12., 4.),
        false,
        0.,
    );
    add_box(
        [-1.9, -10., -0.1],
        [4.5, 12.5, 4.5],
        (0., 32.),
        (4., 12., 4.),
        false,
        0.,
    );
    add_box(
        [1.9, -10., -0.1],
        [4., 12., 4.],
        (16., 48.),
        (4., 12., 4.),
        false,
        0.,
    );
    add_box(
        [1.9, -10., -0.1],
        [4.5, 12.5, 4.5],
        (0., 48.),
        (4., 12., 4.),
        false,
        0.,
    );
    // Cape: a double-sided 10x16 cloth hanging from the shoulders, tilted back and
    // gently waving, as Minecraft draws it. No side faces, so no dark edge gaps.
    if cape.is_some() {
        let tilt = 10.8_f32.to_radians();
        let (st, ct) = tilt.sin_cos();
        let light = [0.35f32, 0.75, 0.56];
        let cols = 5u32;
        let rows = 8u32;
        let point = |i: u32, j: u32| -> [f32; 3] {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            let x = (u - 0.5) * 10.;
            let dy = -v * 16.;
            let wave = (v * 2.5 * std::f32::consts::PI).sin() * 0.4 * v;
            let dz = wave;
            [x, 8. + dy * ct - dz * st, -2.45 + dy * st + dz * ct]
        };
        for j in 0..rows {
            for i in 0..cols {
                let (a, b, c, d) = (
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                );
                let n = [
                    (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                    (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
                ];
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                let r = rotate([n[0] / len, n[1] / len, n[2] / len]);
                let dot = (r[0] * light[0] + r[1] * light[1] + r[2] * light[2]).abs();
                let shade = (0.64 + 0.42 * dot).min(1.12);
                let (u0, u1) = (1. + i as f32, 2. + i as f32);
                let (v0, v1) = (1. + j as f32 * 2., 3. + j as f32 * 2.);
                for (p, uv) in [
                    ([a, b, c], [[u0, v0], [u1, v0], [u1, v1]]),
                    ([a, c, d], [[u0, v0], [u1, v1], [u0, v1]]),
                ] {
                    tris.push(Tri {
                        p: p.map(project),
                        uv,
                        shade,
                        cape: true,
                    });
                }
            }
        }
    }
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for tri in &tris {
        for p in tri.p {
            for (i, v) in [p[0], p[1]].into_iter().enumerate() {
                low[i] = low[i].min(v);
                high[i] = high[i].max(v);
            }
        }
    }
    let (w, h) = (
        (high[0] - low[0]).ceil() as u32 + 1,
        (high[1] - low[1]).ceil() as u32 + 1,
    );
    let mut out = vec![[0u8; 4]; (w * h) as usize];
    let mut depth = vec![f32::NEG_INFINITY; (w * h) as usize];
    for tri in tris {
        let [p0, p1, p2] = tri.p;
        let (e0x, e0y) = (p1[0] - p0[0], p1[1] - p0[1]);
        let (e1x, e1y) = (p2[0] - p0[0], p2[1] - p0[1]);
        let det = e0x * e1y - e0y * e1x;
        if det.abs() < 1e-4 {
            continue;
        }
        let source = match tri.cape {
            true => cape,
            false => Some(skin.as_ref()),
        };
        let Some(source) = source else { continue };
        let xs = tri.p.map(|p| (p[0] - low[0]).clamp(0., w as f32 - 1.));
        let ys = tri.p.map(|p| (p[1] - low[1]).clamp(0., h as f32 - 1.));
        let x_min = xs.iter().cloned().fold(f32::MAX, f32::min) as u32;
        let x_max = xs.iter().cloned().fold(f32::MIN, f32::max) as u32;
        let y_min = ys.iter().cloned().fold(f32::MAX, f32::min) as u32;
        let y_max = ys.iter().cloned().fold(f32::MIN, f32::max) as u32;
        for y in y_min..=y_max {
            for x in x_min..=x_max {
                let (dx, dy) = (
                    x as f32 + 0.5 - (p0[0] - low[0]),
                    y as f32 + 0.5 - (p0[1] - low[1]),
                );
                let w1 = (dx * e1y - dy * e1x) / det;
                let w2 = (e0x * dy - e0y * dx) / det;
                let w0 = 1. - w1 - w2;
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let z = w0 * p0[2] + w1 * p1[2] + w2 * p2[2];
                let idx = (y * w + x) as usize;
                if z <= depth[idx] {
                    continue;
                }
                let u = (w0 * tri.uv[0][0] + w1 * tri.uv[1][0] + w2 * tri.uv[2][0]) as u32;
                let v = (w0 * tri.uv[0][1] + w1 * tri.uv[1][1] + w2 * tri.uv[2][1]) as u32;
                if u >= source.width() || v >= source.height() {
                    continue;
                }
                let c = source.get_pixel(u, v).0;
                if c[3] == 0 {
                    continue;
                }
                depth[idx] = z;
                let shade = tri.shade;
                out[idx] = [
                    (c[0] as f32 * shade).min(255.) as u8,
                    (c[1] as f32 * shade).min(255.) as u8,
                    (c[2] as f32 * shade).min(255.) as u8,
                    c[3],
                ];
            }
        }
    }
    // 2×2 averaged, so the edges are smooth.
    let (dw, dh) = ((w / 2).max(1), (h / 2).max(1));
    let mut small = vec![[0u8; 4]; (dw * dh) as usize];
    for y in 0..dh {
        for x in 0..dw {
            let (mut alpha, mut n, mut rgb) = (0u32, 0u32, [0u32; 3]);
            for dy in 0..2 {
                for dx in 0..2 {
                    let (px, py) = (x * 2 + dx, y * 2 + dy);
                    if px >= w || py >= h {
                        continue;
                    }
                    let c = out[(py * w + px) as usize];
                    alpha += c[3] as u32;
                    if c[3] > 0 {
                        for i in 0..3 {
                            rgb[i] += c[i] as u32 * c[3] as u32;
                        }
                        n += c[3] as u32;
                    }
                }
            }
            small[(y * dw + x) as usize] = match n {
                0 => [0, 0, 0, 0],
                _ => [
                    (rgb[0] / n) as u8,
                    (rgb[1] / n) as u8,
                    (rgb[2] / n) as u8,
                    (alpha / 4) as u8,
                ],
            };
        }
    }
    (small, dw, dh)
}

/// The 64×64 layout every skin uses today, from the old 64×32 one (its left limbs are the right
/// ones).
fn modern(skin: &image::RgbaImage) -> std::borrow::Cow<'_, image::RgbaImage> {
    use std::borrow::Cow;
    if skin.height() == 64 {
        return Cow::Borrowed(skin);
    }
    let mut out = image::RgbaImage::new(64, 64);
    for (from, to) in [
        ((0, 16), (0, 16)),
        ((16, 16), (16, 16)),
        ((40, 16), (40, 16)),
    ] {
        let part = image::imageops::crop_imm(skin, from.0, from.1, 16, 16).to_image();
        image::imageops::replace(&mut out, &part, to.0 as i64, to.1 as i64);
    }
    let leg = image::imageops::crop_imm(skin, 0, 16, 16, 16).to_image();
    image::imageops::replace(&mut out, &leg, 16, 48);
    let arm = image::imageops::crop_imm(skin, 40, 16, 16, 16).to_image();
    image::imageops::replace(&mut out, &arm, 32, 48);
    Cow::Owned(out)
}

/// The cape's outside, 10×16 texels.
pub fn cape_front(cape: &image::RgbaImage) -> Vec<[u8; 4]> {
    let mut out = Vec::with_capacity(160);
    for y in 1..17 {
        for x in 1..11 {
            out.push(cape.get_pixel(x, y).0);
        }
    }
    out
}

/// Keeps `file` as `name`'s skin (or cape), checked first.
pub fn keep(dir: &Path, name: &str, file: &Path, cape: bool) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    keep_bytes(dir, name, &bytes, cape)
}

/// [`keep`] from bytes already read: a picture checked, then saved for `name`.
pub fn keep_bytes(dir: &Path, name: &str, bytes: &[u8], cape: bool) -> Result<(), String> {
    match cape {
        false => read_skin(bytes).map(|_| ())?,
        true => read_cape(bytes).map(|_| ())?,
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (skin, cape_file) = files(dir, name);
    let to = if cape { cape_file } else { skin };
    std::fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))
}

/// Downloads a skin or cape picture from `url` and keeps it for `name`. A page holding the
/// picture (a skin site's page, not the PNG itself) is read once for a link to it.
pub fn download(dir: &Path, name: &str, url: &str, cape: bool) -> Result<(), String> {
    let url = url.trim();
    let body = get_bytes(url)?;
    if keep_bytes(dir, name, &body, cape).is_ok() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&body);
    let link =
        picture_link(&text).ok_or_else(|| format!("{url} is not a skin or cape picture."))?;
    let picture = get_bytes(&link)?;
    keep_bytes(dir, name, &picture, cape).map_err(|e| format!("{link}: {e}"))
}

/// The skin (and cape) of the Minecraft player `name`, from Mojang's public profile APIs: the
/// UUID by name, then the texture links the profile carries (what skin sites show too).
pub fn from_name(name: &str) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type a player name.".into());
    }
    let none = || format!("No Minecraft player is called {name}.");
    let body = get_bytes(&format!(
        "https://api.mojang.com/users/profiles/minecraft/{name}"
    ))
    .map_err(|_| none())?;
    let profile: serde_json::Value = serde_json::from_slice(&body).map_err(|_| none())?;
    let id = profile["id"].as_str().ok_or_else(none)?;
    let body = get_bytes(&format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{id}"
    ))?;
    let profile: serde_json::Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let textures = profile["properties"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["name"] == "textures")
        .and_then(|p| p["value"].as_str())
        .ok_or_else(|| format!("{name} has no skin."))?;
    use base64::Engine as _;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(textures)
        .map_err(|e| e.to_string())?;
    let value: serde_json::Value = serde_json::from_slice(&decoded).map_err(|e| e.to_string())?;
    let link = |kind: &str| {
        value["textures"][kind]["url"]
            .as_str()
            // Mojang's profile names the textures over http; they serve https.
            .map(|url| url.replacen("http://", "https://", 1))
    };
    let skin = link("SKIN").ok_or_else(|| format!("{name} has no skin."))?;
    let skin = get_bytes(&skin)?;
    let cape = match link("CAPE") {
        Some(url) => Some(get_bytes(&url)?),
        None => None,
    };
    Ok((skin, cape))
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    use std::io::Read as _;
    let mut body = Vec::new();
    crate::backend::get(url)?
        .into_reader()
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    Ok(body)
}

/// The first picture link in a page: a Minecraft texture URL, else an https one ending in
/// `.png`.
fn picture_link(text: &str) -> Option<String> {
    let texture = "textures.minecraft.net/texture/";
    if let Some(at) = text.find(texture) {
        let hash: String = text[at + texture.len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if !hash.is_empty() {
            return Some(format!("https://{texture}{hash}"));
        }
    }
    let at = text.find(".png")?;
    let start = text[..at]
        .rfind("https://")
        .or_else(|| text[..at].rfind("http://"))?;
    Some(text[start..at + 4].to_string())
}

/// Drops a forgotten name's files (`Accounts::remove_offline`); missing files are fine.
pub fn forget(dir: &Path, name: &str) {
    let (skin, cape) = files(dir, name);
    let _ = std::fs::remove_file(skin);
    let _ = std::fs::remove_file(cape);
}

/// The variables the game gets for `name`'s look.
pub fn env(dir: &Path, name: &str, look: &Look) -> Vec<(&'static str, String)> {
    let (skin, cape) = files(dir, name);
    let mut out = Vec::new();
    if look.skin && skin.is_file() {
        out.push((SKIN_ENV, skin.to_string_lossy().into_owned()));
        out.push((MODEL_ENV, look.model.name().to_string()));
    }
    if look.cape && cape.is_file() {
        out.push((CAPE_ENV, cape.to_string_lossy().into_owned()));
    }
    out
}

#[cfg(test)]
#[path = "skins/tests.rs"]
mod tests;
