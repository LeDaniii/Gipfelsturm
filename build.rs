//! Dasselbe Bergzeichen für das Fenster und den Windows-Explorer.
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut rgba = Vec::<u8>::new();
    for y in 0..64 {
        for x in 0..64 {
            let u = x as f32 / 64.;
            let v = y as f32 / 64.;
            let dx = (u - 0.18).min(0.82 - u).min(0.);
            let dy = (v - 0.18).min(0.82 - v).min(0.);
            let color = if dx * dx + dy * dy > 0.18 * 0.18 {
                [0, 0, 0, 0]
            } else if (0.18..0.77).contains(&v)
                && u > 0.48 - (v - 0.18) * 0.68
                && u < 0.48 + (v - 0.18) * 0.65
                && u < 0.79 - v * 0.49
            {
                [255, 75, 32, 255]
            } else if (0.36..0.77).contains(&v) && (u - 0.694).abs() < (v - 0.36) * 0.58 {
                [255, 255, 255, 255]
            } else {
                [6, 24, 46, 255]
            };
            rgba.extend(color);
        }
    }
    fs::write(out.join("logo.rgba"), &rgba).unwrap();
    if env::var("TARGET").unwrap() != "x86_64-pc-windows-msvc" {
        return;
    }
    // RT_ICON verwendet ein DIB mit BGRA-Pixeln und einer zusätzlichen 1-Bit-Maske.
    let mut bitmap = Vec::new();
    for word in [40u32, 64, 128, 0x00200001, 0, 64 * 64 * 4, 0, 0, 0, 0] {
        bitmap.extend(word.to_le_bytes());
    }
    for row in rgba.chunks_exact(64 * 4).rev() {
        for p in row.chunks_exact(4) {
            bitmap.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    bitmap.resize(bitmap.len() + 64 * 8, 0);
    let mut icon_group = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    icon_group.extend((bitmap.len() as u32).to_le_bytes());
    icon_group.extend([1, 0]);
    // Standard-.res-Datei direkt an den MSVC-Linker weiterreichen.
    let mut res = Vec::new();
    for (kind, id, data) in [
        (0u32, 0u32, &[][..]),
        (3, 1, bitmap.as_slice()),
        (14, 1, icon_group.as_slice()),
    ] {
        for val in [
            data.len() as u32,
            32,
            kind << 16 | 0xffff,
            id << 16 | 0xffff,
            0,
            if kind == 0 { 0 } else { 0x1030 },
            0,
            0,
        ] {
            res.extend(val.to_le_bytes());
        }
        res.extend(data);
        while !res.len().is_multiple_of(4) {
            res.push(0);
        }
    }
    let file = out.join("logo.res");
    fs::write(&file, res).unwrap();
    println!("cargo:rustc-link-arg-bin=gipfelsturm={}", file.display());
}
