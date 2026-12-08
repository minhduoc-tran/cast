//! Real icons on macOS: the same icon Finder shows for an app, file or
//! folder (via NSWorkspace), rasterised to a small PNG of a given pixel size
//! that GPUI can decode and draw.

use std::ffi::c_void;
use std::path::Path;
use std::ptr;

use objc2::encode::{Encoding, RefEncode};
use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const NS_BITMAP_IMAGE_FILE_TYPE_PNG: usize = 4;

/// Opaque `CGImage`. Declared so objc2's debug-mode message verification sees
/// the real `^{CGImage=}` encoding instead of an Objective-C object (`@`).
#[repr(C)]
struct CGImage {
    _private: [u8; 0],
}

// SAFETY: matches CoreGraphics' `typedef struct CGImage *CGImageRef`.
unsafe impl RefEncode for CGImage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[]));
}

/// PNG bytes of the icon for the app, file or folder at `path`, `pixels`
/// square (AppKit draws it from the icon's closest representation), or
/// `None` if AppKit cannot produce one. Blocking (~10 ms); safe on any
/// thread, and on several at once (each call draws its own NSImage), so the
/// launcher runs it in the background.
pub fn load_app_icon_png(path: &Path, pixels: u32) -> Option<Vec<u8>> {
    let path = NSString::from_str(path.to_str()?);
    // Drains the autoreleased NSImage/NSData right away instead of at the end
    // of the run-loop turn, so loading many icons doesn't pile up memory.
    autoreleasepool(|_| unsafe { icon_png(&path, IconOf::File, pixels) })
}

/// PNG bytes of Finder's icon for a kind of file: an extension (`"pdf"`) or
/// a type identifier (`"public.folder"`). The same for every file of that
/// kind, whatever one file's custom icon or alias badge. Any thread.
pub fn load_type_icon_png(type_name: &str, pixels: u32) -> Option<Vec<u8>> {
    let type_name = NSString::from_str(type_name);
    autoreleasepool(|_| unsafe { icon_png(&type_name, IconOf::Type, pixels) })
}

enum IconOf {
    File,
    Type,
}

/// SAFETY: any thread, inside the caller's autorelease pool. Ownership: `iconForFile:`, `iconForFileType:`,
/// `CGImageForProposedRect:`, `dictionary` and `representationUsingType:`
/// return non-owned (autoreleased) objects; only the `alloc`/`init` bitmap
/// rep is ours to release.
unsafe fn icon_png(target: &NSString, of: IconOf, pixels: u32) -> Option<Vec<u8>> {
    let workspace_class = AnyClass::get(c"NSWorkspace")?;
    let bitmap_class = AnyClass::get(c"NSBitmapImageRep")?;
    let dictionary_class = AnyClass::get(c"NSDictionary")?;

    unsafe {
        let workspace: *mut AnyObject = msg_send![workspace_class, sharedWorkspace];
        // `iconForFileType:` is deprecated in favour of UTType, but takes an
        // extension or identifier string as is, which is all we have.
        let image: *mut AnyObject = match of {
            IconOf::File => msg_send![workspace, iconForFile: target],
            IconOf::Type => msg_send![workspace, iconForFileType: target],
        };
        if image.is_null() {
            return None;
        }

        // No context: the rect is in pixels.
        let side = f64::from(pixels);
        let mut rect = NSRect::new(NSPoint::new(0., 0.), NSSize::new(side, side));
        let no_object: *mut AnyObject = ptr::null_mut();
        let cg_image: *mut CGImage = msg_send![
            image,
            CGImageForProposedRect: &mut rect as *mut NSRect,
            context: no_object,
            hints: no_object
        ];
        if cg_image.is_null() {
            return None;
        }

        let bitmap: *mut AnyObject = msg_send![bitmap_class, alloc];
        let bitmap: *mut AnyObject = msg_send![bitmap, initWithCGImage: cg_image];
        if bitmap.is_null() {
            return None;
        }
        let no_properties: *mut AnyObject = msg_send![dictionary_class, dictionary];
        let png_data: *mut AnyObject = msg_send![
            bitmap,
            representationUsingType: NS_BITMAP_IMAGE_FILE_TYPE_PNG,
            properties: no_properties
        ];

        let png = if png_data.is_null() {
            None
        } else {
            let bytes: *const c_void = msg_send![png_data, bytes];
            let length: usize = msg_send![png_data, length];
            Some(std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec())
        };
        let _: () = msg_send![bitmap, release];
        png
    }
}
