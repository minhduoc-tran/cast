//! Cast's icon in the menu bar, like Raycast's and look's: Cast runs in the
//! background with no Dock icon, and this is where it can always be found
//! (open it, the clipboard, Settings, the welcome window, quit) even when the
//! hotkey is forgotten or taken. Clicks go to the launcher as `MenuBarClick`s.
//!
//! It is Cast's only icon there: an extension has none of its own, its commands
//! are a submenu of this menu.

use std::cell::RefCell;

use cast_config::Language;
use cast_indexing::PluginCommand;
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

/// What was clicked: a row of Cast's own, or a command of an extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuBarClick {
    Cast(MenuBarCommand),
    Extension(PluginCommand),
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

/// Where the extensions' submenus go: below Clipboard History.
const EXTENSIONS_INDEX: usize = 2;
/// The tag of an extension's row, which no Cast row has.
const EXTENSION_TAG: isize = -1;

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
    clicks: async_channel::Sender<MenuBarClick>,
    /// What the submenus show; a command's tag is its index here.
    extensions: RefCell<Vec<PluginCommand>>,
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
                let _ = self.ivars().clicks.try_send(MenuBarClick::Cast(*command));
            }
        }

        /// The action of every row in an extension's submenu.
        #[unsafe(method(extensionItemClicked:))]
        fn extension_item_clicked(&self, item: *mut AnyObject) {
            // SAFETY: AppKit passes the clicked NSMenuItem.
            let tag: isize = unsafe { msg_send![item, tag] };
            let command = usize::try_from(tag).ok().and_then(|index| self.ivars().extensions.borrow().get(index).cloned());
            if let Some(command) = command {
                let _ = self.ivars().clicks.try_send(MenuBarClick::Extension(command));
            }
        }
    }

    unsafe impl NSObjectProtocol for MenuBarTarget {}
);

/// The icon and its menu; they stay in the menu bar while this lives.
pub struct MenuBarItem {
    status_item: Retained<AnyObject>,
    menu: Retained<AnyObject>,
    target: Retained<MenuBarTarget>,
}

impl MenuBarItem {
    /// Main thread only.
    pub fn install(clicks: async_channel::Sender<MenuBarClick>, language: Language) -> Result<Self, String> {
        let status_bar_class = AnyClass::get(c"NSStatusBar").ok_or("NSStatusBar missing")?;
        let menu_class = AnyClass::get(c"NSMenu").ok_or("NSMenu missing")?;
        let item_class = AnyClass::get(c"NSMenuItem").ok_or("NSMenuItem missing")?;
        let target = {
            let this = MenuBarTarget::alloc().set_ivars(TargetState { clicks, extensions: RefCell::default() });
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
                Ok(Self { status_item, menu, target })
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
                // SAFETY: main thread; a row of Cast's own has its `ROWS` index as its tag.
                unsafe {
                    let item: *mut AnyObject = msg_send![&*self.menu, itemWithTag: index as isize];
                    if !item.is_null() {
                        let _: () = msg_send![item, setTitle: &*NSString::from_str(title(*command, language))];
                    }
                }
            }
        });
    }
}

impl MenuBarItem {
    /// One submenu per installed extension, with its commands (which come grouped by extension).
    pub fn set_extensions(&self, commands: &[PluginCommand]) {
        show_extensions(&self.menu, &self.target, commands);
    }

    /// The update row's title: "Check for Updates…", "Update to Cast X…"…
    pub fn set_update_title(&self, title: &str) {
        let Some(index) = ROWS.iter().position(|row| *row == Some(MenuBarCommand::CheckForUpdates)) else {
            return;
        };
        autoreleasepool(|_| {
            // SAFETY: main thread; a row of Cast's own has its `ROWS` index as its tag.
            unsafe {
                let item: *mut AnyObject = msg_send![&*self.menu, itemWithTag: index as isize];
                if !item.is_null() {
                    let _: () = msg_send![item, setTitle: &*NSString::from_str(title)];
                }
            }
        });
    }
}

/// Main thread only.
fn show_extensions(menu: &AnyObject, target: &MenuBarTarget, commands: &[PluginCommand]) {
    if *target.ivars().extensions.borrow() == commands {
        return;
    }
    target.ivars().extensions.replace(commands.to_vec());
    let (Some(menu_class), Some(item_class)) = (AnyClass::get(c"NSMenu"), AnyClass::get(c"NSMenuItem")) else {
        return;
    };
    autoreleasepool(|_| {
        // SAFETY: main thread; the menu retains the items and submenus it
        // is given, so ours (from alloc) are released.
        unsafe {
            let empty = NSString::from_str("");
            loop {
                let old: *mut AnyObject = msg_send![menu, itemWithTag: EXTENSION_TAG];
                if old.is_null() {
                    break;
                }
                let _: () = msg_send![menu, removeItem: old];
            }
            let mut first = 0;
            for (row, group) in commands.chunk_by(|a, b| a.app.path == b.app.path).enumerate() {
                let name = NSString::from_str(&group[0].app.name);
                let submenu: *mut AnyObject = msg_send![menu_class, alloc];
                let submenu: *mut AnyObject = msg_send![submenu, initWithTitle: &*name];
                for (index, command) in group.iter().enumerate() {
                    let title = NSString::from_str(&command.name);
                    let item: *mut AnyObject = msg_send![item_class, alloc];
                    let item: *mut AnyObject =
                        msg_send![item, initWithTitle: &*title, action: sel!(extensionItemClicked:), keyEquivalent: &*empty];
                    let _: () = msg_send![item, setTarget: target];
                    let _: () = msg_send![item, setTag: (first + index) as isize];
                    let _: () = msg_send![submenu, addItem: item];
                    let _: () = msg_send![item, release];
                }
                first += group.len();
                let item: *mut AnyObject = msg_send![item_class, alloc];
                let item: *mut AnyObject =
                    msg_send![item, initWithTitle: &*name, action: None::<Sel>, keyEquivalent: &*empty];
                let _: () = msg_send![item, setTag: EXTENSION_TAG];
                let _: () = msg_send![item, setSubmenu: submenu];
                let _: () = msg_send![menu, insertItem: item, atIndex: (EXTENSIONS_INDEX + row) as isize];
                let _: () = msg_send![item, release];
                let _: () = msg_send![submenu, release];
            }
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;

    fn command(app: &str, id: &str, name: &str) -> PluginCommand {
        let path = std::path::PathBuf::from(format!("/{app}.app"));
        let app = cast_indexing::AppEntry { id: app.into(), name: app.into(), path, version: None, bundle_id: None };
        PluginCommand { app, name: name.into(), id: id.into() }
    }

    unsafe fn titles(menu: &AnyObject) -> Vec<String> {
        unsafe {
            let count: isize = msg_send![menu, numberOfItems];
            (0..count)
                .map(|index| {
                    let item: *mut AnyObject = msg_send![menu, itemAtIndex: index];
                    let title: Retained<NSString> = msg_send![item, title];
                    title.to_string()
                })
                .collect()
        }
    }

    // AppKit wants menus on the main thread, which tests do not run on: run it by hand after a change here.
    #[test]
    #[ignore = "builds AppKit menus off the main thread"]
    fn each_extension_is_a_submenu_that_sends_its_commands() {
        let (sender, clicks) = async_channel::unbounded();
        let target = MenuBarTarget::alloc().set_ivars(TargetState { clicks: sender, extensions: RefCell::default() });
        let commands = [command("A", "pick", "Pick"), command("A", "list", "List"), command("B", "go", "Go")];
        autoreleasepool(|_| unsafe {
            let target: Retained<MenuBarTarget> = msg_send![super(target), init];
            let empty = NSString::from_str("");
            let menu: *mut AnyObject = msg_send![AnyClass::get(c"NSMenu").unwrap(), alloc];
            let menu: *mut AnyObject = msg_send![menu, initWithTitle: &*empty];
            let menu = Retained::from_raw(menu).unwrap();
            for (tag, title) in ["Open", "Clipboard", "", "Settings"].iter().enumerate() {
                let title = NSString::from_str(title);
                let item: *mut AnyObject =
                    msg_send![&*menu, addItemWithTitle: &*title, action: None::<Sel>, keyEquivalent: &*empty];
                let _: () = msg_send![item, setTag: tag as isize];
            }
            show_extensions(&menu, &target, &commands);
            assert_eq!(titles(&menu), ["Open", "Clipboard", "A", "B", "", "Settings"]);
            let rows = [(2_isize, vec!["Pick", "List"]), (3, vec!["Go"])];
            for (row, names) in rows {
                let item: *mut AnyObject = msg_send![&*menu, itemAtIndex: row];
                let submenu: Retained<AnyObject> = msg_send![item, submenu];
                assert_eq!(titles(&submenu), names);
                for index in 0..names.len() {
                    let item: *mut AnyObject = msg_send![&*submenu, itemAtIndex: index as isize];
                    let _: () = msg_send![&*target, extensionItemClicked: item];
                }
            }
            for command in &commands {
                assert_eq!(clicks.try_recv().unwrap(), MenuBarClick::Extension(command.clone()));
            }
            // Cast's own rows are still found by their tag.
            let settings: *mut AnyObject = msg_send![&*menu, itemWithTag: 3_isize];
            let title: Retained<NSString> = msg_send![settings, title];
            assert_eq!(title.to_string(), "Settings");
            show_extensions(&menu, &target, &commands[2..]);
            assert_eq!(titles(&menu), ["Open", "Clipboard", "B", "", "Settings"]);
            show_extensions(&menu, &target, &[]);
            assert_eq!(titles(&menu), ["Open", "Clipboard", "", "Settings"]);
        });
    }
}
