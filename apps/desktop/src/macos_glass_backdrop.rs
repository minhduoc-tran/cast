//! Native macOS Liquid Glass under each launcher card, following look's
//! GlassEffectBackdrop.swift (`NSGlassEffectView`, macOS 26+).
//!
//! One glass view per visible card (search bar, results, settings, home tiles) sits *below* GPUI's
//! Metal view; GPUI draws the card contents on top. The gaps between cards stay
//! fully transparent: the window itself has no background.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::launcher_layout::{CARD_CORNER_RADIUS, CardRect};
use crate::macos_native_window::gpui_ns_view;

/// `NSWindowBelow`: a new subview goes under GPUI's view.
pub(crate) const NS_WINDOW_BELOW: isize = -1;

pub(crate) fn glass_effect_view_class() -> Option<&'static AnyClass> {
    AnyClass::get(c"NSGlassEffectView")
}

/// `NSGlassEffectView` only exists on macOS 26 and later.
pub fn is_liquid_glass_supported() -> bool {
    glass_effect_view_class().is_some()
}

/// A pool of glass views: the first always sits under the search bar, the
/// rest under whichever cards are on screen (2 result panels, the settings
/// card, or N home tiles); spare views are hidden. Views are created on demand
/// and kept, so switching surfaces never allocates after warm-up.
///
/// The pointers are unretained: the container view retains them and lives as
/// long as the launcher window (closing it quits the app).
pub struct GlassCards {
    glass_class: &'static AnyClass,
    container: *mut AnyObject,
    gpui_view: *mut AnyObject,
    tint: Cell<(f64, f64, f64, f64)>,
    search_radius: Cell<f64>,
    views: RefCell<Vec<*mut AnyObject>>,
}

impl GlassCards {
    /// `tint` is sRGB `(red, green, blue, alpha)` in 0.0..=1.0.
    pub fn install(window: &gpui::Window, tint: (f64, f64, f64, f64)) -> Result<Rc<Self>, String> {
        let glass_class = glass_effect_view_class().ok_or("NSGlassEffectView needs macOS 26+")?;
        let gpui_view = gpui_ns_view(window)?;

        // SAFETY: main thread; `gpui_view` is GPUI's live NSView.
        let container: *mut AnyObject = unsafe { msg_send![gpui_view, superview] };
        if container.is_null() {
            return Err("GPUI view has no superview".into());
        }
        Ok(Rc::new(Self {
            glass_class,
            container,
            gpui_view,
            tint: Cell::new(tint),
            search_radius: Cell::new(CARD_CORNER_RADIUS.into()),
            views: RefCell::new(Vec::new()),
        }))
    }

    /// Glass under each of `rects` (window points, top-left origin; the first
    /// is the search bar); every other pooled view is hidden.
    pub fn layout(&self, rects: &[CardRect]) {
        let mut views = self.views.borrow_mut();
        while views.len() < rects.len() {
            let radius = if views.is_empty() { self.search_radius.get() } else { CARD_CORNER_RADIUS.into() };
            match new_glass_view_below(self.glass_class, self.container, self.gpui_view, self.tint.get(), radius) {
                Ok(view) => views.push(view),
                Err(error) => {
                    eprintln!("cast: could not add glass: {error}");
                    break;
                }
            }
        }
        // SAFETY: main thread; the container and all pooled views are alive.
        unsafe {
            let bounds: NSRect = msg_send![self.container, bounds];
            let is_flipped: Bool = msg_send![self.container, isFlipped];
            for (index, view) in views.iter().enumerate() {
                place(*view, rects.get(index).copied(), bounds.size.height, is_flipped.as_bool());
            }
        }
    }

    /// The first keystroke swaps in the result cards. Bring their glass in
    /// with the GPUI panel, leaving the search bar at full strength.
    pub fn reveal_panels(&self, rects: &[CardRect], reduced: bool) {
        self.layout(rects);
        for view in self.views.borrow().iter().take(rects.len()).skip(1) {
            // SAFETY: the live launcher container owns the pooled views.
            let layer: Option<objc2::rc::Retained<objc2_quartz_core::CALayer>> = unsafe { msg_send![*view, layer] };
            if let Some(layer) = layer {
                crate::macos_window_motion::reveal_glass(&layer, reduced);
            }
        }
    }

    /// The first view is reused for the entire sheet in Glass. Update its
    /// native contour and clipping layer together on size and theme changes.
    pub fn set_style(&self, tint: (f64, f64, f64, f64), radius: f64) {
        if self.search_radius.replace(radius) != radius
            && let Some(view) = self.views.borrow().first()
        {
            // SAFETY: the live container retains the pooled glass.
            unsafe { set_radius(*view, radius) };
        }
        self.tint.set(tint);
        let Some(tint_color) = srgb_color(tint) else {
            return;
        };
        for view in self.views.borrow().iter() {
            // SAFETY: main thread; `view` is retained by the live container.
            unsafe {
                let _: () = msg_send![*view, setTintColor: tint_color];
            }
        }
    }
}

/// Autoreleased `NSColor`, or `None` if AppKit's colour class is missing.
pub(crate) fn srgb_color((red, green, blue, alpha): (f64, f64, f64, f64)) -> Option<*mut AnyObject> {
    let color_class = AnyClass::get(c"NSColor")?;
    // SAFETY: main thread; class method returning an autoreleased object.
    Some(unsafe { msg_send![color_class, colorWithSRGBRed: red, green: green, blue: blue, alpha: alpha] })
}

/// Shows `view` at `rect` (window points, top-left origin), or hides it.
/// SAFETY: main thread; `view` is a live NSView.
pub(crate) unsafe fn place(view: *mut AnyObject, rect: Option<CardRect>, container_height: f64, flipped: bool) {
    let Some(rect) = rect else {
        let _: () = unsafe { msg_send![view, setHidden: Bool::YES] };
        return;
    };
    let (x, y, width, height) = (rect.x as f64, rect.y as f64, rect.width as f64, rect.height as f64);
    // `CardRect` is top-left based; AppKit views are bottom-left unless flipped.
    let origin_y = if flipped { y } else { container_height - y - height };
    let frame = NSRect::new(NSPoint::new(x, origin_y), NSSize::new(width, height));
    unsafe {
        let _: () = msg_send![view, setFrame: frame];
        let _: () = msg_send![view, setHidden: Bool::NO];
    }
}

/// A glass view with rounded corners, added under GPUI's view (also the notes window's, see
/// `macos_window_glass`).
pub(crate) fn new_glass_view_below(
    glass_class: &AnyClass,
    container: *mut AnyObject,
    gpui_view: *mut AnyObject,
    tint: (f64, f64, f64, f64),
    corner_radius: f64,
) -> Result<*mut AnyObject, String> {
    let view_class = AnyClass::get(c"NSView").ok_or("NSView class not found")?;
    let tint_color = srgb_color(tint).ok_or("NSColor class not found")?;

    // SAFETY: main thread; pointers are null-checked. Ownership: `alloc`/`new`
    // give +1, `addSubview:`/`setContentView:` retain, so we release ours.
    unsafe {
        let glass: *mut AnyObject = msg_send![glass_class, alloc];
        let glass: *mut AnyObject = msg_send![glass, initWithFrame: NSRect::ZERO];
        if glass.is_null() {
            return Err("failed to create NSGlassEffectView".into());
        }
        let _: () = msg_send![glass, setTintColor: tint_color];
        // The glass casts a soft shadow past its frame, which shows as a smudge
        // around the cards over light windows: clip it to the rounded card.
        let _: () = msg_send![glass, setWantsLayer: Bool::YES];
        set_radius(glass, corner_radius);

        // The glass draws nothing until it has a content view to embed.
        let content: *mut AnyObject = msg_send![view_class, new];
        let _: () = msg_send![glass, setContentView: content];
        let _: () = msg_send![content, release];

        let _: () = msg_send![container, addSubview: glass, positioned: NS_WINDOW_BELOW, relativeTo: gpui_view];
        let _: () = msg_send![glass, release];
        Ok(glass)
    }
}

/// SAFETY: main thread, a live, layer-backed NSGlassEffectView.
unsafe fn set_radius(glass: *mut AnyObject, radius: f64) {
    unsafe {
        let _: () = msg_send![glass, setCornerRadius: radius];
        let layer: *mut AnyObject = msg_send![glass, layer];
        if !layer.is_null() {
            let _: () = msg_send![layer, setCornerRadius: radius];
            let _: () = msg_send![layer, setMasksToBounds: Bool::YES];
        }
    }
}
