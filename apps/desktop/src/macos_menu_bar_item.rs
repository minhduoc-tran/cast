//! Cast's icon in the menu bar, like Raycast's and look's: Cast runs in the
//! background with no Dock icon, and this is where it can always be found
//! (open it, the clipboard, Settings, the welcome window, quit) even when the
//! hotkey is forgotten or taken. Clicks go to the launcher as `MenuBarCommand`s.

use cast_config::Language;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject, NSObjectProtocol, Sel};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send, sel};
use objc2_foundation::NSString;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuBarCommand {
    Open,
    ClipboardHistory,
    Settings,
    Welcome,
    /// "Check for Updates…", or "Update to Cast X…" once one is out.
    CheckForUpdates,
    Quit,
}

/// The menu, top to bottom; `None` is a separator. A row's tag is its index here.
const ROWS: [Option<MenuBarCommand>; 8] = [
    Some(MenuBarCommand::Open),
    Some(MenuBarCommand::ClipboardHistory),
    None,
    Some(MenuBarCommand::Settings),
    Some(MenuBarCommand::Welcome),
    Some(MenuBarCommand::CheckForUpdates),
    None,
    Some(MenuBarCommand::Quit),
];

/// `NSVariableStatusItemLength`.
const VARIABLE_LENGTH: f64 = -1.;

fn title(command: MenuBarCommand, language: Language) -> &'static str {
    match (command, language) {
        (MenuBarCommand::Open, Language::En) => "Open Cast",
        (MenuBarCommand::Open, Language::Vi) => "Mở Cast",
        (MenuBarCommand::ClipboardHistory, Language::En) => "Clipboard History",
        (MenuBarCommand::ClipboardHistory, Language::Vi) => "Lịch sử clipboard",
        (MenuBarCommand::Settings, Language::En) => "Settings…",
        (MenuBarCommand::Settings, Language::Vi) => "Cài đặt…",
        (MenuBarCommand::Welcome, Language::En) => "Welcome to Cast",
        (MenuBarCommand::Welcome, Language::Vi) => "Chào mừng đến với Cast",
        // Its title changes with the update state (`set_update_title`).
        (MenuBarCommand::CheckForUpdates, _) => crate::app_update_strings::AppUpdateStrings::for_language(language).menu_check,
        (MenuBarCommand::Quit, Language::En) => "Quit Cast",
        (MenuBarCommand::Quit, Language::Vi) => "Thoát Cast",
    }
}

pub(crate) struct TargetState {
    commands: async_channel::Sender<MenuBarCommand>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "CastMenuBarTarget"]
    #[ivars = TargetState]
    pub(crate) struct MenuBarTarget;

    impl MenuBarTarget {
        /// Every row's action; its tag says which.
        #[unsafe(method(menuItemClicked:))]
        fn menu_item_clicked(&self, item: *mut AnyObject) {
            // SAFETY: AppKit passes the clicked NSMenuItem.
            let tag: isize = unsafe { msg_send![item, tag] };
            if let Some(Some(command)) = usize::try_from(tag).ok().and_then(|index| ROWS.get(index)) {
                let _ = self.ivars().commands.try_send(*command);
            }
        }
    }

    unsafe impl NSObjectProtocol for MenuBarTarget {}
);

/// The icon and its menu; they stay in the menu bar while this lives.
pub struct MenuBarItem {
    status_item: Retained<AnyObject>,
    menu: Retained<AnyObject>,
    _target: Retained<MenuBarTarget>,
}

impl MenuBarItem {
    /// Main thread only.
    pub fn install(commands: async_channel::Sender<MenuBarCommand>, language: Language) -> Result<Self, String> {
        let status_bar_class = AnyClass::get(c"NSStatusBar").ok_or("NSStatusBar missing")?;
        let menu_class = AnyClass::get(c"NSMenu").ok_or("NSMenu missing")?;
        let item_class = AnyClass::get(c"NSMenuItem").ok_or("NSMenuItem missing")?;
        let target = {
            let this = MenuBarTarget::alloc().set_ivars(TargetState { commands });
            // SAFETY: NSObject's designated initializer.
            let target: Retained<MenuBarTarget> = unsafe { msg_send![super(this), init] };
            target
        };
        autoreleasepool(|_| {
            // SAFETY: main thread; AppKit objects are null-checked, and the
            // autoreleased ones we keep are retained.
            unsafe {
                let status_bar: *mut AnyObject = msg_send![status_bar_class, systemStatusBar];
                let status_item: *mut AnyObject = msg_send![status_bar, statusItemWithLength: VARIABLE_LENGTH];
                let status_item = Retained::retain(status_item).ok_or("no status item")?;
                let button: *mut AnyObject = msg_send![&*status_item, button];
                if !button.is_null() {
                    let image = menu_bar_image();
                    if image.is_null() {
                        let _: () = msg_send![button, setTitle: &*NSString::from_str("Cast")];
                    } else {
                        let _: () = msg_send![button, setImage: image];
                    }
                    let _: () = msg_send![button, setToolTip: &*NSString::from_str("Cast")];
                }

                let menu: *mut AnyObject = msg_send![menu_class, alloc];
                let menu: *mut AnyObject = msg_send![menu, initWithTitle: &*NSString::from_str("Cast")];
                let menu = Retained::from_raw(menu).ok_or("no menu")?;
                let action: Sel = sel!(menuItemClicked:);
                let empty = NSString::from_str("");
                for (tag, row) in ROWS.iter().enumerate() {
                    let item: *mut AnyObject = match row {
                        None => msg_send![item_class, separatorItem],
                        Some(command) => {
                            let item: *mut AnyObject = msg_send![item_class, alloc];
                            let title = NSString::from_str(title(*command, language));
                            let item: *mut AnyObject =
                                msg_send![item, initWithTitle: &*title, action: action, keyEquivalent: &*empty];
                            let _: () = msg_send![item, setTarget: &*target];
                            let _: () = msg_send![item, setTag: tag as isize];
                            // The menu retains it; ours (from alloc) goes.
                            let _: () = msg_send![&*menu, addItem: item];
                            let _: () = msg_send![item, release];
                            continue;
                        }
                    };
                    let _: () = msg_send![&*menu, addItem: item];
                }
                let _: () = msg_send![&*status_item, setMenu: &*menu];
                Ok(Self { status_item, menu, _target: target })
            }
        })
    }

    /// The menu in the UI language, after it changes.
    pub fn set_language(&self, language: Language) {
        autoreleasepool(|_| {
            for (index, row) in ROWS.iter().enumerate() {
                let Some(command) = row else {
                    continue;
                };
                // SAFETY: main thread; the menu holds `ROWS.len()` items.
                unsafe {
                    let item: *mut AnyObject = msg_send![&*self.menu, itemAtIndex: index as isize];
                    if !item.is_null() {
                        let _: () = msg_send![item, setTitle: &*NSString::from_str(title(*command, language))];
                    }
                }
            }
        });
    }
}

impl MenuBarItem {
    /// The update row's title: "Check for Updates…", "Update to Cast X…"…
    pub fn set_update_title(&self, title: &str) {
        let Some(index) = ROWS.iter().position(|row| *row == Some(MenuBarCommand::CheckForUpdates)) else {
            return;
        };
        autoreleasepool(|_| {
            // SAFETY: main thread; the menu holds `ROWS.len()` items.
            unsafe {
                let item: *mut AnyObject = msg_send![&*self.menu, itemAtIndex: index as isize];
                if !item.is_null() {
                    let _: () = msg_send![item, setTitle: &*NSString::from_str(title)];
                }
            }
        });
    }
}

impl Drop for MenuBarItem {
    fn drop(&mut self) {
        let Some(status_bar_class) = AnyClass::get(c"NSStatusBar") else {
            return;
        };
        // SAFETY: main thread; the item came from the system status bar.
        unsafe {
            let status_bar: *mut AnyObject = msg_send![status_bar_class, systemStatusBar];
            let _: () = msg_send![status_bar, removeStatusItem: &*self.status_item];
        }
    }
}

/// An SF Symbol (a magnifier, like the app icon's), as a template image so
/// it follows the menu bar's light/dark look; null if unavailable.
/// SAFETY: main thread, inside an autorelease pool.
unsafe fn menu_bar_image() -> *mut AnyObject {
    let Some(image_class) = AnyClass::get(c"NSImage") else {
        return std::ptr::null_mut();
    };
    let description = NSString::from_str("Cast");
    for name in ["sparkle.magnifyingglass", "magnifyingglass"] {
        let name = NSString::from_str(name);
        // SAFETY: class method returning an autoreleased image or nil.
        let image: *mut AnyObject =
            unsafe { msg_send![image_class, imageWithSystemSymbolName: &*name, accessibilityDescription: &*description] };
        if !image.is_null() {
            // SAFETY: a live NSImage.
            let _: () = unsafe { msg_send![image, setTemplate: Bool::YES] };
            return image;
        }
    }
    std::ptr::null_mut()
}
