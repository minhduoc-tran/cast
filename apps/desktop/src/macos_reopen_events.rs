//! Opening Cast.app again while it runs (Finder, Spotlight, Launchpad,
//! `open`) sends the app a "reopen" Apple Event. gpui only passes it on when
//! no window is visible, and the hidden launcher is a 1-point window, so it
//! never would: this takes the event itself and tells the launcher, like
//! Raycast showing its window when launched again.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObject, NSObjectProtocol, Sel};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send, sel};

/// `kCoreEventClass` and `kAEReopenApplication`.
const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
const REOPEN_APPLICATION: u32 = u32::from_be_bytes(*b"rapp");

pub(crate) struct HandlerState {
    reopened: async_channel::Sender<()>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "CastReopenHandler"]
    #[ivars = HandlerState]
    pub(crate) struct ReopenHandler;

    impl ReopenHandler {
        #[unsafe(method(handleReopen:withReplyEvent:))]
        fn handle_reopen(&self, _event: *mut AnyObject, _reply: *mut AnyObject) {
            let _ = self.ivars().reopened.try_send(());
        }
    }

    unsafe impl NSObjectProtocol for ReopenHandler {}
);

/// Takes over the reopen event; it arrives on `reopened` while the returned
/// handler lives (keep it for the app's lifetime). Main thread only.
pub fn listen_for_reopen(reopened: async_channel::Sender<()>) -> Result<Retained<ReopenHandler>, String> {
    let manager_class = AnyClass::get(c"NSAppleEventManager").ok_or("NSAppleEventManager missing")?;
    let handler = {
        let this = ReopenHandler::alloc().set_ivars(HandlerState { reopened });
        // SAFETY: NSObject's designated initializer.
        let handler: Retained<ReopenHandler> = unsafe { msg_send![super(this), init] };
        handler
    };
    let selector: Sel = sel!(handleReopen:withReplyEvent:);
    // SAFETY: main thread; the shared manager keeps an unretained reference
    // to the handler, which the caller keeps alive.
    unsafe {
        let manager: *mut AnyObject = msg_send![manager_class, sharedAppleEventManager];
        if manager.is_null() {
            return Err("no Apple Event manager".into());
        }
        let _: () = msg_send![
            manager,
            setEventHandler: &*handler,
            andSelector: selector,
            forEventClass: CORE_EVENT_CLASS,
            andEventID: REOPEN_APPLICATION
        ];
    }
    Ok(handler)
}
