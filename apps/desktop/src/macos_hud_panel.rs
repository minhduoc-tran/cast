//! The HUD: a small glass pill near the bottom of the screen that says what
//! a command did ("Wi-Fi: On"), like Raycast's. A native `NSPanel` rather
//! than a GPUI window: it must show while the launcher is hidden, never take
//! focus, and let clicks through.
//!
//! One panel is made on first use and reused; it lives as long as the app.

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::macos_glass_backdrop::{glass_effect_view_class, srgb_color};

const HUD_HEIGHT: f64 = 40.;
const HUD_PADDING_X: f64 = 20.;
/// Above the Dock, which `visibleFrame` already excludes.
const HUD_BOTTOM_OFFSET: f64 = 80.;
const HUD_FONT_SIZE: f64 = 14.;
/// `NSFontWeightMedium`.
const FONT_WEIGHT_MEDIUM: f64 = 0.23;

const STYLE_BORDERLESS_NONACTIVATING: usize = 1 << 7;
const BACKING_BUFFERED: usize = 2;
/// `NSStatusWindowLevel`: over normal windows and full-screen apps.
const STATUS_WINDOW_LEVEL: isize = 25;
/// All Spaces, stays put, over full screen, skipped by ⌘`.
const COLLECTION_BEHAVIOR: usize = 1 | (1 << 4) | (1 << 6) | (1 << 8);
/// `NSVisualEffectMaterialHUDWindow` / `…StateActive`, before macOS 26.
const MATERIAL_HUD: isize = 13;
const EFFECT_STATE_ACTIVE: isize = 1;

pub struct HudPanel {
    panel: *mut AnyObject,
    label: *mut AnyObject,
}

impl HudPanel {
    pub fn new() -> Result<Self, String> {
        let panel_class = AnyClass::get(c"NSPanel").ok_or("NSPanel class not found")?;
        let text_field_class = AnyClass::get(c"NSTextField").ok_or("NSTextField class not found")?;
        let color_class = AnyClass::get(c"NSColor").ok_or("NSColor class not found")?;
        let font_class = AnyClass::get(c"NSFont").ok_or("NSFont class not found")?;
        let backdrop = new_backdrop_view()?;
        let frame = NSRect::new(NSPoint::new(0., 0.), NSSize::new(200., HUD_HEIGHT));

        // SAFETY: main thread; objects are null-checked. The panel keeps our
        // +1 from `alloc` for the app's lifetime; views are retained by their
        // superviews, so our references to them are released.
        unsafe {
            let panel: *mut AnyObject = msg_send![panel_class, alloc];
            let panel: *mut AnyObject = msg_send![
                panel,
                initWithContentRect: frame,
                styleMask: STYLE_BORDERLESS_NONACTIVATING,
                backing: BACKING_BUFFERED,
                defer: Bool::NO
            ];
            if panel.is_null() {
                return Err("failed to create the HUD panel".into());
            }
            let clear: *mut AnyObject = msg_send![color_class, clearColor];
            let _: () = msg_send![panel, setOpaque: Bool::NO];
            let _: () = msg_send![panel, setBackgroundColor: clear];
            let _: () = msg_send![panel, setHasShadow: Bool::NO];
            let _: () = msg_send![panel, setLevel: STATUS_WINDOW_LEVEL];
            let _: () = msg_send![panel, setCollectionBehavior: COLLECTION_BEHAVIOR];
            let _: () = msg_send![panel, setIgnoresMouseEvents: Bool::YES];
            // Still shown after the launcher hides the app.
            let _: () = msg_send![panel, setCanHide: Bool::NO];
            let _: () = msg_send![panel, setHidesOnDeactivate: Bool::NO];
            let _: () = msg_send![panel, setReleasedWhenClosed: Bool::NO];
            let _: () = msg_send![panel, setContentView: backdrop.view];
            let _: () = msg_send![backdrop.view, release];

            let empty = NSString::from_str("");
            let label: *mut AnyObject = msg_send![text_field_class, labelWithString: &*empty];
            let font: *mut AnyObject = msg_send![font_class, systemFontOfSize: HUD_FONT_SIZE, weight: FONT_WEIGHT_MEDIUM];
            let text_color: *mut AnyObject = msg_send![color_class, labelColor];
            let _: () = msg_send![label, setFont: font];
            let _: () = msg_send![label, setTextColor: text_color];
            let _: () = msg_send![backdrop.content, addSubview: label];
            Ok(Self { panel, label })
        }
    }

    /// Shows `text` on the screen with the key window, tinted like the cards.
    pub fn show(&self, text: &str, dark: bool, tint: (f64, f64, f64, f64)) {
        let text = NSString::from_str(text);
        // SAFETY: main thread; the panel and label live as long as `self`.
        unsafe {
            let _: () = msg_send![self.label, setStringValue: &*text];
            let label_size: NSSize = msg_send![self.label, fittingSize];
            let width = (label_size.width + 2. * HUD_PADDING_X).ceil();
            let label_origin = NSPoint::new(HUD_PADDING_X, ((HUD_HEIGHT - label_size.height) / 2.).round());
            let _: () = msg_send![self.label, setFrame: NSRect::new(label_origin, label_size)];

            set_appearance(self.panel, dark);
            let content: *mut AnyObject = msg_send![self.panel, contentView];
            if let Some(color) = srgb_color(tint) {
                let tints: Bool = msg_send![content, respondsToSelector: objc2::sel!(setTintColor:)];
                if tints.as_bool() {
                    let _: () = msg_send![content, setTintColor: color];
                }
            }

            let Some(screen) = main_screen() else {
                return;
            };
            let visible: NSRect = msg_send![screen, visibleFrame];
            let origin = NSPoint::new(
                (visible.origin.x + (visible.size.width - width) / 2.).round(),
                visible.origin.y + HUD_BOTTOM_OFFSET,
            );
            let frame = NSRect::new(origin, NSSize::new(width, HUD_HEIGHT));
            let _: () = msg_send![self.panel, setFrame: frame, display: Bool::YES];
            let _: () = msg_send![self.panel, orderFrontRegardless];
        }
    }

    pub fn hide(&self) {
        // SAFETY: main thread; the panel lives as long as `self`.
        unsafe {
            let _: () = msg_send![self.panel, orderOut: std::ptr::null::<AnyObject>()];
        }
    }
}

/// The pill behind the text, and the view the text goes in.
struct Backdrop {
    view: *mut AnyObject,
    content: *mut AnyObject,
}

/// Liquid Glass on macOS 26+, the HUD material before. `view` is +1.
fn new_backdrop_view() -> Result<Backdrop, String> {
    let view_class = AnyClass::get(c"NSView").ok_or("NSView class not found")?;
    let radius = HUD_HEIGHT / 2.;
    // SAFETY: main thread; classes exist (checked) and results are null-checked.
    unsafe {
        if let Some(glass_class) = glass_effect_view_class() {
            let glass: *mut AnyObject = msg_send![glass_class, new];
            let content: *mut AnyObject = msg_send![view_class, new];
            if glass.is_null() || content.is_null() {
                return Err("failed to create the HUD glass".into());
            }
            let _: () = msg_send![glass, setCornerRadius: radius];
            let _: () = msg_send![glass, setContentView: content];
            let _: () = msg_send![content, release];
            return Ok(Backdrop { view: glass, content });
        }
        let effect_class = AnyClass::get(c"NSVisualEffectView").ok_or("NSVisualEffectView class not found")?;
        let effect: *mut AnyObject = msg_send![effect_class, new];
        if effect.is_null() {
            return Err("failed to create the HUD backdrop".into());
        }
        let _: () = msg_send![effect, setMaterial: MATERIAL_HUD];
        let _: () = msg_send![effect, setState: EFFECT_STATE_ACTIVE];
        let _: () = msg_send![effect, setWantsLayer: Bool::YES];
        let layer: *mut AnyObject = msg_send![effect, layer];
        if !layer.is_null() {
            let _: () = msg_send![layer, setCornerRadius: radius];
            let _: () = msg_send![layer, setMasksToBounds: Bool::YES];
        }
        Ok(Backdrop { view: effect, content: effect })
    }
}

/// The screen with the key window (where the user is looking).
fn main_screen() -> Option<*mut AnyObject> {
    let screen_class = AnyClass::get(c"NSScreen")?;
    // SAFETY: main thread; class method returning an autoreleased object.
    let screen: *mut AnyObject = unsafe { msg_send![screen_class, mainScreen] };
    (!screen.is_null()).then_some(screen)
}

/// Dark or light glass and text, matching the launcher theme.
unsafe fn set_appearance(panel: *mut AnyObject, dark: bool) {
    let Some(appearance_class) = AnyClass::get(c"NSAppearance") else {
        return;
    };
    let name = NSString::from_str(if dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" });
    // SAFETY (caller): main thread; `panel` is a live NSPanel.
    unsafe {
        let appearance: *mut AnyObject = msg_send![appearance_class, appearanceNamed: &*name];
        let _: () = msg_send![panel, setAppearance: appearance];
    }
}
