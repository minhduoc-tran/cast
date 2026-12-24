//! Turning a copied image (PNG, JPEG or TIFF bytes off the pasteboard) into a
//! history clip: the full image as PNG, plus a small preview for the panels.
//! Decoding and encoding a screenshot takes a few hundred ms, so this runs on
//! a background thread.

use std::io::Cursor;
use std::sync::Arc;

use cast_clipboard::ClipImage;
use image::{DynamicImage, ImageFormat};

/// The preview fits in this square: sharp in the detail panel on Retina,
/// and a few hundred KB at most.
const PREVIEW_MAX_SIDE: u32 = 640;

/// Larger images are not kept (8K is 7680 px wide).
const MAX_SIDE: u32 = 10_000;
/// Decoded pixels may take at most this much memory while converting.
const MAX_DECODE_BYTES: u64 = 400 * 1024 * 1024;

/// `None` if the bytes are not an image the decoder knows, or too big.
pub fn prepare_clip_image(bytes: &[u8]) -> Option<ClipImage> {
    let (format, decoded) = decode_clip_image(bytes)?;
    // A PNG is kept as copied; anything else is re-encoded once.
    let png: Arc<[u8]> = if format == ImageFormat::Png { bytes.into() } else { encode_png(&decoded)?.into() };
    // A small image is its own preview (shared, not stored twice).
    let preview_png = if decoded.width().max(decoded.height()) > PREVIEW_MAX_SIDE {
        encode_png(&decoded.thumbnail(PREVIEW_MAX_SIDE, PREVIEW_MAX_SIDE))?.into()
    } else {
        Arc::clone(&png)
    };
    Some(ClipImage { png, preview_png, width: decoded.width(), height: decoded.height() })
}

/// A validated full-size PNG for Notes, without a history thumbnail.
pub fn attachment_png(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let (format, decoded) = decode_clip_image(&bytes)?;
    if format == ImageFormat::Png { Some(bytes) } else { encode_png(&decoded) }
}

fn decode_clip_image(bytes: &[u8]) -> Option<(ImageFormat, DynamicImage)> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(limits);
    let format = reader.format()?;
    Some((format, reader.decode().ok()?))
}

fn encode_png(image: &DynamicImage) -> Option<Vec<u8>> {
    let mut png = Vec::new();
    image.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).ok()?;
    Some(png)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
        let image = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(width, height, image::Rgba([9, 8, 7, 255])));
        let mut bytes = Vec::new();
        image.write_to(&mut Cursor::new(&mut bytes), format).unwrap();
        bytes
    }

    #[test]
    fn small_png_is_kept_as_is_and_previews_itself() {
        let png = encoded(4, 3, ImageFormat::Png);
        let clip = prepare_clip_image(&png).unwrap();
        assert_eq!((clip.width, clip.height), (4, 3));
        assert_eq!(&*clip.png, &png[..]);
        assert_eq!(clip.preview_png, clip.png);
    }

    #[test]
    fn tiff_becomes_png_and_big_images_get_a_small_preview() {
        let clip = prepare_clip_image(&encoded(1280, 640, ImageFormat::Tiff)).unwrap();
        assert_eq!(image::guess_format(&clip.png).unwrap(), ImageFormat::Png);
        let preview = image::load_from_memory(&clip.preview_png).unwrap();
        assert_eq!((preview.width(), preview.height()), (PREVIEW_MAX_SIDE, PREVIEW_MAX_SIDE / 2));
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(prepare_clip_image(b"definitely not an image").is_none());
    }
}
