//! A photo from the camera window (a frame of its video): copied to the
//! clipboard (as PNG, with a TIFF copy, like any copied image) or saved to
//! the Desktop as JPEG, named like a screenshot. Both are done off the main thread;
//! the HUD then says it worked.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use gpui::Context;

use super::LauncherView;
use super::camera_actions::PhotoUse;
use crate::camera_capture::{CameraFrame, PhotoResult};
use crate::camera_strings::CameraStrings;
use crate::local_clock::{LocalTime, local_now};

impl LauncherView {
    pub(super) fn use_photo(&mut self, photo: PhotoResult, photo_use: PhotoUse, cx: &mut Context<Self>) {
        let strings = CameraStrings::for_language(self.settings.language);
        let frame = match photo {
            Ok(frame) => frame,
            Err(error) => {
                eprintln!("cast: photo: {error}");
                return self.show_hud(strings.photo_failed, cx);
            }
        };
        match photo_use {
            PhotoUse::Copy => self.copy_photo(frame, strings, cx),
            PhotoUse::Save => self.save_photo(frame, strings, cx),
        }
    }

    fn copy_photo(&mut self, frame: CameraFrame, strings: &'static CameraStrings, cx: &mut Context<Self>) {
        let png = cx.background_executor().spawn(async move { encode_png(frame) });
        cx.spawn(async move |this, cx| {
            let png = png.await;
            let _ = this.update(cx, |this, cx| {
                #[cfg(target_os = "macos")]
                let copied = png.as_ref().ok().and_then(|png| crate::macos_pasteboard::write_image(png)).is_some();
                #[cfg(not(target_os = "macos"))]
                let copied = false;
                if let Err(error) = &png {
                    eprintln!("cast: could not copy the photo: {error}");
                }
                this.show_hud(if copied { strings.photo_copied } else { strings.photo_failed }, cx);
            });
        })
        .detach();
    }

    fn save_photo(&mut self, frame: CameraFrame, strings: &'static CameraStrings, cx: &mut Context<Self>) {
        let time = local_now();
        let saved = cx.background_executor().spawn(async move {
            let jpeg = encode_jpeg(frame).map_err(std::io::Error::other)?;
            let desktop = PathBuf::from(std::env::var_os("HOME").ok_or(ErrorKind::NotFound)?).join("Desktop");
            write_new_photo(&desktop, strings, time, &jpeg)
        });
        cx.spawn(async move |this, cx| {
            let saved = saved.await;
            let _ = this.update(cx, |this, cx| match saved {
                Ok(_) => this.show_hud(strings.photo_saved, cx),
                Err(error) => {
                    eprintln!("cast: could not save the photo: {error}");
                    this.show_hud(strings.photo_failed, cx);
                }
            });
        })
        .detach();
    }
}

/// JPEG quality of a saved photo: indistinguishable, a fraction of PNG's size.
const JPEG_QUALITY: u8 = 92;

fn rgba_image(frame: CameraFrame) -> Result<image::RgbaImage, image::ImageError> {
    let CameraFrame { width, height, rgba } = frame;
    image::RgbaImage::from_raw(width, height, rgba).ok_or_else(|| {
        let limit = image::error::LimitErrorKind::DimensionError;
        image::ImageError::Limits(image::error::LimitError::from_kind(limit))
    })
}

fn encode_png(frame: CameraFrame) -> Result<Vec<u8>, image::ImageError> {
    let mut png = std::io::Cursor::new(Vec::new());
    rgba_image(frame)?.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}

fn encode_jpeg(frame: CameraFrame) -> Result<Vec<u8>, image::ImageError> {
    let rgb = image::DynamicImage::ImageRgba8(rgba_image(frame)?).into_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).encode_image(&rgb)?;
    Ok(jpeg)
}

/// Writes `jpeg` under the first free name in `folder`: "Cast Photo
/// 2026-12-06 at 20.51.03.jpg", then "… (2).jpg" for another photo within
/// the same second. Created only if new, so two photos never share a file.
fn write_new_photo(folder: &Path, strings: &CameraStrings, time: LocalTime, jpeg: &[u8]) -> std::io::Result<PathBuf> {
    for copy in 1..100 {
        let path = folder.join(photo_file_name(strings, time, copy));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => return file.write_all(jpeg).map(|()| path),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

fn photo_file_name(strings: &CameraStrings, time: LocalTime, copy: u32) -> String {
    let LocalTime { year, month, day, hour, minute, second, .. } = time;
    let stem = format!(
        "{} {year:04}-{month:02}-{day:02} {} {hour:02}.{minute:02}.{second:02}",
        strings.file_prefix, strings.file_at
    );
    if copy == 1 { format!("{stem}.jpg") } else { format!("{stem} ({copy}).jpg") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::Language;

    const TIME: LocalTime = LocalTime { year: 2026, month: 12, day: 6, weekday: 0, hour: 20, minute: 5, second: 3 };

    #[test]
    fn photo_names_read_like_screenshots() {
        let en = CameraStrings::for_language(Language::En);
        assert_eq!(photo_file_name(en, TIME, 1), "Cast Photo 2026-12-06 at 20.05.03.jpg");
        assert_eq!(photo_file_name(en, TIME, 2), "Cast Photo 2026-12-06 at 20.05.03 (2).jpg");
        let vi = CameraStrings::for_language(Language::Vi);
        assert_eq!(photo_file_name(vi, TIME, 1), "Ảnh cast 2026-12-06 lúc 20.05.03.jpg");
    }

    #[test]
    fn photos_in_the_same_second_get_their_own_files() {
        let folder = std::env::temp_dir().join(format!("cast-photo-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let en = CameraStrings::for_language(Language::En);
        let first = write_new_photo(&folder, en, TIME, b"one").unwrap();
        let second = write_new_photo(&folder, en, TIME, b"two").unwrap();
        assert_ne!(first, second);
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        assert_eq!(std::fs::read(&second).unwrap(), b"two");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    fn frame() -> CameraFrame {
        CameraFrame { width: 4, height: 3, rgba: vec![200; 4 * 3 * 4] }
    }

    #[test]
    fn a_frame_becomes_a_png_or_a_jpeg() {
        assert_eq!(image::guess_format(&encode_png(frame()).unwrap()).unwrap(), image::ImageFormat::Png);
        assert_eq!(image::guess_format(&encode_jpeg(frame()).unwrap()).unwrap(), image::ImageFormat::Jpeg);
        let short = CameraFrame { width: 4, height: 3, rgba: vec![0; 5] };
        assert!(encode_png(short).is_err());
    }
}
