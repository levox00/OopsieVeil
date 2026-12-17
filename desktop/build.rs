use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};

// Windows loads the small and large window icons directly from bitmap resources.
// Keep all frames 32-bit so the transparent corners survive at any display scale.
const SIZES: [u32; 8] = [16, 20, 24, 32, 48, 64, 128, 256];

fn main() {
    println!("cargo:rerun-if-changed=assets/oopsieveil.svg");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let tree = usvg::Tree::from_data(
        include_bytes!("assets/oopsieveil.svg"),
        &usvg::Options::default(),
    )
    .expect("invalid OopsieVeil icon");

    let mut directory = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut frames = Vec::new();
    for size in SIZES {
        let scale = size as f32 / tree.size().width();
        let mut pixels = tiny_skia::Pixmap::new(size, size).unwrap();
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixels.as_mut(),
        );
        let rgba: Vec<u8> = pixels
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect();
        if size == 128 {
            fs::write(out.join("icon.rgba"), &rgba).unwrap();
        }

        // ICO directory entries use zero for a dimension of 256.
        let offset = 6 + 16 * SIZES.len() + frames.len();
        let frame = bitmap(size, &rgba);
        directory.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        directory.extend((frame.len() as u32).to_le_bytes());
        directory.extend((offset as u32).to_le_bytes());
        frames.extend(frame);
    }
    directory.extend(frames);
    let ico = out.join("oopsieveil.ico");
    fs::write(&ico, directory).unwrap();
    let rc = out.join("oopsieveil.rc");
    fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"\n",
            ico.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    embed_resource::compile(rc, embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed Windows application icon");
}

fn bitmap(size: u32, rgba: &[u8]) -> Vec<u8> {
    // BITMAPINFOHEADER includes both bottom-up BGRA and a DWORD-aligned AND mask.
    let mut frame = Vec::new();
    for field in [40, size, size * 2, (32 << 16) | 1, 0, 0, 0, 0, 0, 0] {
        frame.extend(field.to_le_bytes());
    }
    let rows = rgba.chunks_exact(size as usize * 4).rev();
    for row in rows.clone() {
        for p in row.as_chunks::<4>().0 {
            frame.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    for row in rows {
        let mut mask = vec![0; size.div_ceil(32) as usize * 4];
        for (x, p) in row.as_chunks::<4>().0.iter().enumerate() {
            if p[3] == 0 {
                mask[x / 8] |= 0x80 >> (x % 8);
            }
        }
        frame.extend(mask);
    }
    frame
}
