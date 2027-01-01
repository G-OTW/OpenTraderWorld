//! Pictures of a PDF report. A PNG is decoded, laid on white (a PDF image has no alpha
//! channel of its own) and compressed again; a JPEG goes in as it is, PDF reads it natively.

use std::io::Write;

use super::Image;

/// Most pixels decoded: a file may claim any size.
const MAX_PIXELS: u64 = 30_000_000;

/// `None` for a type a PDF cannot hold, a damaged file or one too large.
pub fn load(bytes: &[u8]) -> Option<Image> {
    if bytes.starts_with(b"\x89PNG") {
        png_image(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        jpeg_image(bytes)
    } else {
        None
    }
}

fn png_image(bytes: &[u8]) -> Option<Image> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    let (width, height) = (r.info().width, r.info().height);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()?];
    let frame = r.next_frame(&mut buf).ok()?;
    let px = &buf[..frame.buffer_size()];
    let on_white = |c: u8, a: u8| ((u32::from(c) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8;
    let (gray, raw) = match frame.color_type {
        png::ColorType::Rgb => (false, px.to_vec()),
        png::ColorType::Rgba => (false, px.chunks_exact(4).flat_map(|p| [on_white(p[0], p[3]), on_white(p[1], p[3]), on_white(p[2], p[3])]).collect()),
        png::ColorType::Grayscale => (true, px.to_vec()),
        png::ColorType::GrayscaleAlpha => (true, px.chunks_exact(2).map(|p| on_white(p[0], p[1])).collect()),
        png::ColorType::Indexed => return None,
    };
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).ok()?;
    Some(Image { width, height, gray, filter: "FlateDecode", data: z.finish().ok()? })
}

/// Size and channels from the frame header. Four channels (CMYK) are left out: writers
/// disagree on their polarity.
fn jpeg_image(bytes: &[u8]) -> Option<Image> {
    let mut i = 2;
    loop {
        if *bytes.get(i)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(i + 1)?;
        if marker == 0xFF {
            i += 1;
            continue;
        }
        let len = usize::from(u16::from_be_bytes([*bytes.get(i + 2)?, *bytes.get(i + 3)?]));
        if (0xC0..=0xC2).contains(&marker) {
            let f = bytes.get(i + 4..i + 10)?;
            let (height, width) = (u32::from(u16::from_be_bytes([f[1], f[2]])), u32::from(u16::from_be_bytes([f[3], f[4]])));
            if width == 0 || height == 0 || !matches!(f[5], 1 | 3) {
                return None;
            }
            return Some(Image { width, height, gray: f[5] == 1, filter: "DCTDecode", data: bytes.to_vec() });
        }
        if marker == 0xDA || len < 2 {
            return None;
        }
        i += 2 + len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transparent_png_is_laid_on_white() {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, 2, 1);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&[10, 20, 30, 255, 0, 0, 0, 0]).unwrap();
        let img = load(&out).unwrap();
        assert_eq!((img.width, img.height, img.gray), (2, 1, false));
        let mut raw = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&img.data[..]), &mut raw).unwrap();
        assert_eq!(raw, [10, 20, 30, 255, 255, 255]);
        assert!(load(&out[..20]).is_none(), "a cut file");
    }

    #[test]
    fn a_jpeg_gives_its_size_and_other_types_are_refused() {
        let jpg = [0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 0, 0, 0xFF, 0xC0, 0, 17, 8, 0, 40, 0, 60, 3, 0, 0];
        let img = load(&jpg).unwrap();
        assert_eq!((img.width, img.height, img.filter), (60, 40, "DCTDecode"));
        assert!(load(b"GIF89a").is_none());
        assert!(load(&jpg[..6]).is_none());
    }
}
