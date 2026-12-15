//! Offline erzeugter Texturatlas. cargo run --release --example fichten
use glam::{vec3, Vec3};
use image::{Rgba, RgbaImage};

struct Brush {
    canvas: RgbaImage,
    seed: u32,
}
impl Brush {
    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16777216.
    }
    fn spot(&mut self, x: f32, y: f32, r: f32, h: f32, col: Vec3, rough: f32) {
        let t = (x - r) as i32;
        let l = (y - h) as i32;
        for i in t..=(x + r) as i32 {
            for j in l..=(y + h) as i32 {
                if !(0..1024).contains(&i) || !(0..2048).contains(&j) {
                    continue;
                }
                let dx = (i as f32 - x) / r;
                let dy = (j as f32 - y) / h;
                if dx * dx + dy * dy > 1.0 - self.rnd() * rough {
                    continue;
                }
                let c = col * (0.94 - 0.09 * dy - 0.06 * dx + self.rnd() * 0.10);
                self.canvas.put_pixel(
                    i as u32,
                    j as u32,
                    Rgba([c.x as u8, c.y as u8, c.z as u8, 255]),
                );
            }
        }
    }
    fn tree(&mut self, index: usize) {
        let base = vec3(73., 56., 49.);
        for j in 35..2048 {
            let t = j as f32 / 2048.;
            self.spot(512., j as f32, 3. + 15. * t, 2., base, 0.12);
        }
        let snow = [0.78, 0.55, 0.93, 0.32][index];
        let levels = [38, 43, 35, 46][index];
        let width = [424., 332., 396., 410.][index];
        for level in (0..levels).rev() {
            let frac = level as f32 / levels as f32;
            let y = 45. + frac * 1810. + self.rnd() * 25.;
            let a0 = level as f32 * 2.4;
            let mut branches = (0..9)
                .map(|k| {
                    let a = a0 + (k as f32 + self.rnd() * 0.67) * 0.698;
                    let len = (28. + width * frac.powf(0.82)) * (0.63 + 0.38 * self.rnd());
                    (a.sin(), a.cos(), len)
                })
                .collect::<Vec<_>>();
            branches.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (depth, dir, len) in branches {
                let fall = (0.04 + frac * 0.21 + self.rnd() * 0.35) * len;
                let steps = (len / 4.0) as i32;
                let shade = 0.73 - 0.23 * dir + 0.12 * depth + 0.16 * self.rnd();
                for k in 0..steps {
                    let t = k as f32 / steps as f32;
                    let x = 512. + dir * len * t;
                    let yy = y + fall * (1. - (1. - t).powf(1.7)) - t * t * len * 0.09
                        + depth * len * t * 0.10;
                    let cross = (0.4 + t * 0.6) * (1. - t * 0.86);
                    let size = (22. + len * 0.31) * cross * (0.56 + self.rnd() * 0.85);
                    let lit = shade * (0.62 + 0.48 * t);
                    let color = vec3(42., 66., 65.) * lit;
                    self.spot(x, yy, 4., 4., base * lit, 0.25);
                    for n in 0..6 {
                        let sign = if n % 2 == 0 { 1. } else { -1. };
                        let a = sign * depth * (0.4 + self.rnd() * 0.7) + dir * 0.56;
                        let b = self.rnd() * 0.85 + 0.12;
                        let mut xx = x;
                        let mut y2 = yy;
                        for q in 0..(size * 0.55) as i32 {
                            let s = q as f32 / (size * 0.55);
                            xx += a * 1.9 + (self.rnd() - 0.5) * 2.;
                            y2 += b * (1. + s * 1.4) + (self.rnd() - 0.55) * 2.;
                            let c = color * (0.5 + self.rnd() + s * 0.48);
                            let r = (1. - s * 0.8) * 6.0;
                            self.spot(xx, y2, r, r * 1.5, c, 0.9);
                        }
                    }
                    if self.rnd() < snow {
                        let r = (0.19 * size + 4.) * (0.6 + self.rnd() * 0.65);
                        let xx = x + (self.rnd() - 0.5) * size * 0.7;
                        let y2 = yy + (self.rnd() - 0.58) * size * 0.34;
                        let light = (lit + t * 0.17 + 0.04 + self.rnd() * 0.11).min(1.1);
                        let col = vec3(224., 234., 240.) * light + vec3(-12., 0., 12.);
                        self.spot(xx, y2 + r * 0.4, r * 1.52, r * 1.1, col * 0.66, 0.35);
                        self.spot(xx, y2 - r * 0.15, r * 1.47, r, col, 0.24);
                        for _ in 0..4 {
                            let dx = self.rnd() * 2. - 1.;
                            let dy = self.rnd() - 0.67;
                            self.spot(xx + dx * r, y2 + dy * r, r * 0.65, r * 0.86, col, 0.3);
                        }
                    }
                }
            }
        }
    }
}
fn main() {
    let mut atlas = RgbaImage::new(2048, 1024);
    for i in 0..4 {
        let mut b = Brush {
            canvas: RgbaImage::new(1024, 2048),
            seed: 1277529 + i * 19791,
        };
        b.tree(i as usize);
        for y in 0..1024 {
            for x in 0..512 {
                let mut n = 0;
                let mut col = Vec3::ZERO;
                for u in 0..2 {
                    for v in 0..2 {
                        let p = b.canvas.get_pixel(2 * x + u, 2 * y + v);
                        if p[3] > 0 {
                            col += vec3(p[0] as f32, p[1] as f32, p[2] as f32);
                            n += 1;
                        }
                    }
                }
                col /= n.max(1) as f32;
                atlas.put_pixel(
                    i * 512 + x,
                    y,
                    Rgba([col.x as u8, col.y as u8, col.z as u8, (n * 255 / 4) as u8]),
                );
            }
        }
    }
    atlas.save("assets/fichten.png").unwrap();
}
