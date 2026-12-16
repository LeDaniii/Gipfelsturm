use crate::geometry::rgb;
use fontdue::Font;
use glam::{vec2, Vec2, Vec4};
use std::collections::HashMap;

#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct UiVertex {
    pos: Vec2,
    uv: Vec2,
    color: Vec4,
}

#[derive(Clone, Copy)]
struct Glyph {
    uv: Vec2,
    ofs: Vec2,
    size: Vec2,
    advance: f32,
}
const AT: f32 = 2048.;
const SIZES: [f32; 2] = [52., 112.];
pub const DARK: u32 = 0x06182e;
pub const WHITE: u32 = 0xffffff;
pub const ICE: u32 = 0xb9d3e6;
pub const FIRE: u32 = 0xff4b20;
pub const MINT: u32 = 0x60efc5;
pub const GOLD: u32 = 0xffbf51;

pub fn banners() -> image::RgbaImage {
    let f = Font::from_bytes(
        include_bytes!("../assets/BarlowCondensed-ExtraBoldItalic.ttf") as &[u8],
        Default::default(),
    )
    .unwrap();
    // Fünf Spalten mit je 28 Bannern. Das Format in alpine.wgsl mitführen.
    let mut out = image::RgbaImage::new(5120, 7168);
    for (row, msg) in [
        "GIPFELSTURM",
        "ZIEL",
        "START",
        "ZWISCHENZEIT",
        "STREIF",
        "KITZBÜHEL",
        "12345678",
        "1.663 m",
        "LAUBERHORN",
        "WENGEN",
        "WASSERSTATION",
        "HUNDSCHOPF",
        "KERNEN-S",
        "HANNEGGSCHUSS",
        "2.315 m",
        "JUNGFRAU",
        "SASLONG",
        "GRÖDEN",
        "2.249 m",
        "KAMELBUCKEL",
        "CIASLAT",
        "SÜDTIROL",
        "TUNNELSPRUNG",
        "VAL GARDENA",
        "STELVIO",
        "BORMIO",
        "2.255 m",
        "SAN PIETRO",
        "CARCENTINA",
        "LA ROCCA",
        "CIUK",
        "VALTELLINA",
        "KANDAHAR",
        "GARMISCH",
        "1.690 m",
        "FREIER FALL",
        "92 %",
        "EISHANG",
        "KREUZECKBAHN",
        "KREUZJOCH",
        "CORVIGLIA",
        "ST. MORITZ",
        "2.840 m",
        "FREE FALL",
        "100 %",
        "SEESPRUNG",
        "SALASTRAINS",
        "ENGADIN",
        "NATIONALE",
        "CRANS-MONTANA",
        "2.514 m",
        "BELLA LUI",
        "CRY D’ER",
        "MARMOTTES",
        "SAUT DES 4000",
        "VALAIS",
        "BIRDS OF PREY",
        "BEAVER CREEK",
        "3.483 m",
        "THE BRINK",
        "THE ABYSS",
        "OLYMPIABAKKEN",
        "KVITFJELL",
        "1.020 m",
        "RUSSISPRANGET",
        "TOMMY MOE",
        "OLYMPIA DELLE TOFANE",
        "CORTINA",
        "2.320 m",
        "TOFANA SCHUSS",
        "PALE DI RUMERLO",
        "L’ÉCLIPSE",
        "COURCHEVEL",
        "2.235 m",
        "MUR DU SON",
        "MUR DE LA BUX",
        "KÄLBERLOCH",
        "ZAUCHENSEE",
        "2.176 m",
        "GAMSKOGEL",
        "KÄLBERLOCH",
        "PLANAI",
        "SCHLADMING",
        "958 m",
        "GANSLERN",
        "KITZBÜHEL",
        &crate::course::metres(crate::ganslern::INFO.start),
        "MIRAMONTI",
        "CAMPIGLIO",
        &crate::course::metres(crate::campiglio::INFO.start),
        "LEVI BLACK",
        "LEVI",
        &crate::course::metres(crate::levi::INFO.start),
        "CHUENISBÄRGLI",
        "ADELBODEN",
        &crate::course::metres(crate::adelboden::INFO.start),
        "LAUBERHORN",
        "WENGEN",
        &crate::course::metres(crate::wengen_slalom::INFO.start),
        "FLACHAU",
        "SALZBURG",
        &crate::course::metres(crate::flachau::INFO.start),
        "HOCHFILZEN",
        "TIROL",
        "BIATHLON",
        "STRAFRUNDE",
        "SPRINT",
        "PILLERSEETAL",
        "WELTCUP",
        "SCHIESSSTAND",
        "BERGISEL",
        "INNSBRUCK",
        "KULM",
        "BAD MITTERNDORF",
        "SKIFLIEGEN",
        "SKISPRINGEN",
        "TIROL",
        "STEIERMARK",
        "100",
        "110",
        "120",
        "130",
        "140",
        "150",
        "160",
        "170",
        "180",
        "190",
        "200",
        "210",
        "220",
        "230",
        "240",
        "250",
    ]
    .iter()
    .enumerate()
    {
        let px = match row {
            0 | 3 | 8 | 11 | 32 | 35 | 39 | 40 | 41 | 43 | 45 | 48 | 51 | 52 | 53 => 171.,
            10 | 13 | 19 | 22 | 23 | 27 | 28 | 31 | 38 | 46 => 149.,
            16 | 17 | 21 | 24 | 25 | 29 | 33 | 37 => 190.,
            5 => 188.,
            49 | 54 => 129.,
            6 => 195.,
            _ => 228.,
        };
        let px = if row >= 56 {
            let width: f32 = msg
                .chars()
                .map(|ch| f.metrics(ch, 180.).advance_width)
                .sum();
            (180. * 955. / width).min(221.)
        } else {
            px
        };
        let width: f32 = msg.chars().map(|ch| f.metrics(ch, px).advance_width).sum();
        let mut x = (1024. - width) * 0.5;
        for (index, ch) in msg.chars().enumerate() {
            if row == 6 {
                x = 128. * index as f32 + 64. - f.metrics(ch, px).advance_width * 0.5;
            }
            let (g, a) = f.rasterize(ch, px);
            for j in 0..g.height {
                for i in 0..g.width {
                    let u = x.round() as i32 + g.xmin + i as i32;
                    let v = (row % 28 * 256 + 128) as i32 + (px * 0.35) as i32
                        - g.ymin
                        - g.height as i32
                        + j as i32;
                    if (0..1024).contains(&u) && (0..7168).contains(&v) {
                        out.put_pixel(
                            u as u32 + (row as u32 / 28) * 1024,
                            v as u32,
                            image::Rgba([255, 255, 255, a[j * g.width + i]]),
                        );
                    }
                }
            }
            x += g.advance_width;
        }
    }
    out
}
pub struct Canvas {
    pub atlas: image::RgbaImage,
    pub v: Vec<UiVertex>,
    map: HashMap<(usize, char), Glyph>,
    pub w: f32,
    pub h: f32,
}
impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        let fonts = [
            Font::from_bytes(
                include_bytes!("../assets/Barlow-SemiBold.ttf") as &[u8],
                Default::default(),
            )
            .unwrap(),
            Font::from_bytes(
                include_bytes!("../assets/BarlowCondensed-ExtraBoldItalic.ttf") as &[u8],
                Default::default(),
            )
            .unwrap(),
        ];
        let mut atlas = image::RgbaImage::new(2048, 2048);
        let mut map = HashMap::new();
        for x in 0..6 {
            for y in 0..6 {
                atlas.put_pixel(x, y, image::Rgba([255; 4]));
            }
        }
        let (mut x, mut y, mut line) = (10, 1, 0);
        for (f, font) in fonts.iter().enumerate() {
            for c in (' '..='~').chain('À'..='ÿ').chain("–·→←↑↓−×…•©’".chars())
            {
                let (g, pixels) = font.rasterize(c, SIZES[f]);
                let (a, b) = (g.width as u32, g.height as u32);
                if x + a + 4 >= 2048 {
                    x = 2;
                    y += line + 6;
                    line = 0;
                }
                line = line.max(b);
                assert!(y + b < 2048);
                for i in 0..a {
                    for j in 0..b {
                        atlas.put_pixel(
                            x + i,
                            y + j,
                            image::Rgba([255, 255, 255, pixels[(i + j * a) as usize]]),
                        );
                    }
                }
                map.insert(
                    (f, c),
                    Glyph {
                        uv: vec2(x as f32, y as f32) / AT,
                        ofs: vec2(g.xmin as f32, -(g.ymin as f32 + b as f32)),
                        size: vec2(a as f32, b as f32),
                        advance: g.advance_width,
                    },
                );
                x += a + 6;
            }
        }
        let mut c = Self {
            atlas,
            map,
            v: vec![],
            w: 0.,
            h: 0.,
        };
        c.resize(w, h);
        c
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        let s = (1440. / w as f32).max(810. / h as f32);
        self.w = w as f32 * s;
        self.h = h as f32 * s;
    }
    fn vertex(&self, p: Vec2, uv: Vec2, color: Vec4) -> UiVertex {
        UiVertex {
            pos: p * vec2(2. / self.w, -2. / self.h) + vec2(-1., 1.),
            uv,
            color,
        }
    }
    fn quad(&mut self, p: [Vec2; 4], uv: [Vec2; 4], col: [Vec4; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.v.push(self.vertex(p[i], uv[i], col[i]));
        }
    }
    pub fn polygon(&mut self, p: [Vec2; 4], c: u32, a: f32) {
        self.quad(p, [Vec2::splat(3. / AT); 4], [rgb(c).extend(a); 4]);
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, t: f32, color: u32, alpha: f32) {
        let n = (b - a).normalize_or_zero().perp() * t * 0.5;
        self.polygon([a + n, b + n, b - n, a - n], color, alpha);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32, a: f32) {
        self.grad(x, y, w, h, color, a, a);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32, a: f32, b: f32) {
        let color = rgb(color);
        self.quad(
            [
                vec2(x, y),
                vec2(x + w, y),
                vec2(x + w, y + h),
                vec2(x, y + h),
            ],
            [Vec2::splat(3. / AT); 4],
            [
                color.extend(a),
                color.extend(b),
                color.extend(b),
                color.extend(a),
            ],
        );
    }
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        let d = h * 0.18;
        self.polygon(
            [
                vec2(x + d, y),
                vec2(x + w + d, y),
                vec2(x + w, y + h),
                vec2(x, y + h),
            ],
            c,
            a,
        );
    }
    fn glyph(&self, f: usize, c: char) -> Glyph {
        self.map
            .get(&(f, c))
            .copied()
            .unwrap_or(self.map[&(f, '?')])
    }
    pub fn width(&self, f: usize, txt: &str, px: f32) -> f32 {
        txt.chars().map(|c| self.glyph(f, c).advance).sum::<f32>() * px / SIZES[f]
    }
    pub fn write(&mut self, f: usize, txt: &str, x: f32, y: f32, px: f32, c: u32) {
        let mut cursor = vec2(x, y);
        let scale = px / SIZES[f];
        for ch in txt.chars() {
            let gl = self.glyph(f, ch);
            let a = cursor + gl.ofs * scale;
            let b = a + gl.size * scale;
            let u = gl.uv;
            let v = u + gl.size / AT;
            if gl.size.x > 0. {
                self.quad(
                    [a, vec2(b.x, a.y), b, vec2(a.x, b.y)],
                    [u, vec2(v.x, u.y), v, vec2(u.x, v.y)],
                    [rgb(c).extend(1.); 4],
                );
            }
            cursor.x += gl.advance * scale;
        }
    }
    pub fn label(&mut self, t: &str, x: f32, y: f32, size: f32, c: u32) {
        self.write(0, t, x, y, size, c)
    }
    pub fn big(&mut self, t: &str, x: f32, y: f32, size: f32, c: u32) {
        self.write(1, t, x, y, size, c)
    }
    pub fn right(&mut self, f: usize, t: &str, x: f32, y: f32, size: f32, c: u32) {
        self.write(f, t, x - self.width(f, t, size), y, size, c)
    }
    pub fn mid(&mut self, f: usize, t: &str, x: f32, y: f32, size: f32, c: u32) {
        self.write(f, t, x - self.width(f, t, size) * 0.5, y, size, c)
    }
    pub fn fit(&mut self, t: &str, x: f32, y: f32, size: f32, w: f32, c: u32) {
        self.label(
            t,
            x,
            y,
            size.min(size * w / self.width(0, t, size).max(1.)),
            c,
        );
    }
    pub fn peak(&mut self, x: f32, y: f32, size: f32) {
        let p = |i: f32, j: f32| vec2(x + i * size, y + j * size);
        self.polygon(
            [p(0., 0.88), p(0.61, 0.), p(0.82, 0.31), p(0.49, 0.88)],
            FIRE,
            1.,
        );
        self.polygon(
            [p(0.62, 0.88), p(1.02, 0.23), p(1.44, 0.88), p(1.13, 0.88)],
            WHITE,
            1.,
        );
    }
}
