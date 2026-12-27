//! Icon files: checked before Windows reads one chosen by the user, and written for the pictures of TabSpace.

/// Larger files are refused: a complete icon has a tenth of it.
pub const MOST: usize = 1024 * 1024;
const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?).into())
}
fn long(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn long_be(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// True for a file that is an icon from one end to the other: each image is inside, complete, and at most 256 pixels wide.
pub fn is_sound(file: &[u8]) -> bool {
    let images = word(file, 4).filter(|n| (1..=64).contains(n));
    let head = word(file, 0) == Some(0) && word(file, 2) == Some(1) && file.len() <= MOST;
    head && images.is_some_and(|n| (0..n as usize).all(|i| image(file, 6 + 16 * i).is_some()))
}

fn image(file: &[u8], entry: usize) -> Option<()> {
    let (size, from) = (long(file, entry + 8)? as usize, long(file, entry + 12)? as usize);
    let data = file.get(from..from.checked_add(size)?)?;
    let fits = |v: u32| (1..=256).contains(&v);
    if data.starts_with(&PNG) {
        return (data.get(12..16)? == b"IHDR" && fits(long_be(data, 16)?) && fits(long_be(data, 20)?)).then_some(());
    }
    let (w, h, depth) = (long(data, 4)?, long(data, 8)? / 2, word(data, 14)?);
    if long(data, 0)? != 40 || !fits(w) || !fits(h) || !matches!(depth, 1 | 4 | 8 | 24 | 32) || long(data, 16)? != 0 {
        return None;
    }
    // The colors, the image, then one bit for each point. Lines are whole numbers of 4 bytes.
    let line = |bits: u32| (w * bits).div_ceil(32) * 4;
    let used = long(data, 32)?;
    let colors = match depth {
        24 | 32 => 0,
        _ if used == 0 => 1 << depth,
        _ => used.min(256),
    };
    let need = 40 + colors * 4 + h * (line(depth) + line(1));
    (data.len() >= need as usize).then_some(())
}

/// Icon file made of square images: their side, and their points 0xAARRGGBB from the top.
pub fn build(images: &[(u32, Vec<u32>)]) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [0, 1, images.len() as u16] {
        out.extend(v.to_le_bytes());
    }
    let mut from = 6 + 16 * images.len() as u32;
    let size = |n: u32| 40 + n * n * 4 + n * n.div_ceil(32) * 4;
    for &(n, _) in images {
        // 256 is written 0.
        out.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        out.extend(size(n).to_le_bytes());
        out.extend(from.to_le_bytes());
        from += size(n);
    }
    for (n, points) in images {
        for v in [40, *n, n * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            out.extend(v.to_le_bytes());
        }
        for row in points.chunks(*n as usize).rev() {
            row.iter().for_each(|p| out.extend(p.to_le_bytes()));
        }
        out.resize(out.len() + (n * n.div_ceil(32) * 4) as usize, 0);
    }
    out
}

/// Short number of a file, for its name.
pub fn number(file: &[u8]) -> u64 {
    file.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        build(&[(16, vec![0xff12_3456; 256]), (48, vec![0; 48 * 48])])
    }

    #[test]
    fn what_is_built_is_sound_and_a_shorter_one_is_not() {
        let f = sample();
        assert!(is_sound(&f));
        for cut in 0..f.len() {
            assert!(!is_sound(&f[..cut]), "cut at {cut}");
        }
    }

    #[test]
    fn a_file_that_lies_is_refused() {
        let with = |at: usize, bytes: &[u8]| {
            let mut f = sample();
            f[at..at + bytes.len()].copy_from_slice(bytes);
            is_sound(&f)
        };
        assert!(!with(2, &[2]), "a pointer of the mouse");
        assert!(!with(4, &[0, 0]) && !with(4, &[65, 0]), "number of images");
        assert!(!with(14, &[0xff; 4]) && !with(18, &[0xff; 4]), "an image outside the file");
        let first = 6 + 32;
        assert!(!with(first + 4, &1000_u32.to_le_bytes()) && !with(first + 4, &[0; 4]), "width");
        assert!(!with(first + 8, &[0xff; 4]), "height");
        assert!(!with(first + 14, &[13]), "depth");
        assert!(!with(first + 16, &[3]), "compressed");
        assert!(!is_sound(&vec![0; MOST + 1]) && !is_sound(b"MZ"));
    }

    #[test]
    fn an_image_in_png_is_measured_too() {
        let png = |side: u32| {
            let mut data = [&PNG[..], &13_u32.to_be_bytes(), b"IHDR"].concat();
            data.extend([side, side].map(u32::to_be_bytes).concat());
            let mut f = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
            f.extend((data.len() as u32).to_le_bytes());
            f.extend(22_u32.to_le_bytes());
            [f, data].concat()
        };
        assert!(is_sound(&png(256)) && !is_sound(&png(60_000)));
    }
}
