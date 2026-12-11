//! The command list. Search ranks by match quality, not by this order.

use crate::{CommandId, CommandSpec, CommandText};

const fn text(name: &'static str, description: &'static str) -> CommandText {
    CommandText { name, description }
}

const fn command(
    id: CommandId,
    en: CommandText,
    vi: CommandText,
    keywords: &'static [&'static str],
    needs_confirmation: bool,
) -> CommandSpec {
    CommandSpec { id, en, vi, keywords, needs_confirmation }
}

pub const COMMANDS: [CommandSpec; 26] = [
    command(
        CommandId::LockScreen,
        text("Lock Screen", "Lock the Mac right away."),
        text("Khoá màn hình", "Khoá máy ngay lập tức."),
        &["khoá máy"],
        false,
    ),
    command(
        CommandId::Sleep,
        text("Sleep", "Put the Mac to sleep."),
        text("Ngủ", "Cho máy ngủ."),
        &["suspend"],
        false,
    ),
    command(
        CommandId::SleepDisplays,
        text("Sleep Displays", "Turn the displays off; apps keep running."),
        text("Tắt màn hình", "Tắt màn hình, ứng dụng vẫn chạy."),
        &["display off", "screen off"],
        false,
    ),
    command(
        CommandId::ScreenSaver,
        text("Start Screen Saver", "Start the screen saver."),
        text("Bật trình bảo vệ màn hình", "Chạy trình bảo vệ màn hình."),
        &["screensaver"],
        false,
    ),
    command(
        CommandId::Restart,
        text("Restart", "Restart the Mac."),
        text("Khởi động lại", "Khởi động lại máy."),
        &["reboot"],
        true,
    ),
    command(
        CommandId::ShutDown,
        text("Shut Down", "Shut the Mac down."),
        text("Tắt máy", "Tắt nguồn máy."),
        &["shutdown", "power off"],
        true,
    ),
    command(
        CommandId::LogOut,
        text("Log Out", "Log out of this account."),
        text("Đăng xuất", "Đăng xuất khỏi tài khoản này."),
        &["logout", "sign out"],
        true,
    ),
    command(
        CommandId::EmptyTrash,
        text("Empty Trash", "Permanently delete everything in the Trash."),
        text("Dọn thùng rác", "Xoá vĩnh viễn mọi thứ trong Thùng rác."),
        &["trash", "bin"],
        true,
    ),
    command(
        CommandId::CleanAiJunk,
        text(
            "Clean Up",
            "Find browser, app and developer caches (Homebrew, npm, Go…) and what AI tools left (old /tmp scratch, orphaned MCP and dev servers), then pick what to remove.",
        ),
        text(
            "Dọn dẹp",
            "Quét cache trình duyệt, ứng dụng, công cụ lập trình (Homebrew, npm, Go…) và thứ AI để lại (file tạm cũ, MCP và dev server chạy sót) rồi chọn cái cần xoá.",
        ),
        &[
            "cache", "clear cache", "browser", "homebrew", "ai", "ai leftovers", "mcp", "cleanup", "junk", "tmp", "rac",
            "don dep", "don rac ai", "xoa cache",
        ],
        // The review window is the confirmation.
        false,
    ),
    command(
        CommandId::EjectDisks,
        text("Eject All Disks", "Eject every external drive and disk image."),
        text("Tháo tất cả ổ đĩa", "Tháo mọi ổ cứng ngoài và ổ đĩa ảnh."),
        &["eject", "unmount"],
        false,
    ),
    command(
        CommandId::ToggleDarkMode,
        text("Toggle Dark Mode", "Switch between the light and dark appearance."),
        text("Bật/tắt chế độ tối", "Chuyển giao diện sáng / tối."),
        &["appearance", "theme", "giao diện"],
        false,
    ),
    command(
        CommandId::ToggleBluetooth,
        text("Toggle Bluetooth", "Turn Bluetooth on or off."),
        text("Bật/tắt Bluetooth", "Bật hoặc tắt Bluetooth."),
        &[],
        false,
    ),
    command(
        CommandId::ToggleWifi,
        text("Toggle Wi-Fi", "Turn Wi-Fi on or off."),
        text("Bật/tắt Wi-Fi", "Bật hoặc tắt Wi-Fi."),
        &["wifi", "wireless", "mạng"],
        false,
    ),
    command(
        CommandId::ToggleKeepAwake,
        text("Toggle Keep Awake", "Stop the Mac and its display from sleeping, or let them sleep again."),
        text("Bật/tắt giữ thức", "Giữ máy và màn hình không ngủ, hoặc cho ngủ lại."),
        &["caffeinate", "awake"],
        false,
    ),
    command(
        CommandId::ToggleMute,
        text("Toggle Mute", "Mute or unmute the sound output."),
        text("Bật/tắt tiếng", "Tắt hoặc bật lại âm thanh."),
        &["mute", "sound", "volume", "âm thanh"],
        false,
    ),
    command(
        CommandId::ClipboardHistory,
        text("Clipboard History", "Search what you copied, then paste it into the app in front."),
        text("Lịch sử clipboard", "Tìm lại những gì đã copy rồi dán vào app đang dùng."),
        &["clip", "paste", "copy", "dán", "sao chép", "bộ nhớ tạm"],
        false,
    ),
    command(
        CommandId::SearchEmoji,
        text("Search Emoji", "Find an emoji by name, then paste it into the app in front."),
        text("Tìm emoji", "Tìm emoji theo tên rồi dán vào app đang dùng."),
        &["emoji", "emoticon", "smiley", "symbol", "biểu tượng cảm xúc", "mặt cười", "icon"],
        false,
    ),
    command(
        CommandId::SearchFiles,
        text("Search Files", "Find a file or folder by name, then open it."),
        text("Tìm tệp", "Tìm tệp hoặc thư mục theo tên rồi mở."),
        &["file", "folder", "finder", "document", "tệp", "thư mục", "tài liệu"],
        false,
    ),
    command(
        CommandId::OpenCamera,
        text("Open Camera", "See yourself before a call, and take a photo."),
        text("Mở camera", "Soi mình trước cuộc gọi, và chụp ảnh."),
        &["camera", "webcam", "selfie", "mirror", "facetime", "máy ảnh", "chụp ảnh", "soi gương", "gương"],
        false,
    ),
    command(
        CommandId::OpenNotes,
        text("Quick Notes", "Jot things down in a notes window; they save as you type."),
        text("Ghi chú nhanh", "Ghi lại mọi thứ trong cửa sổ ghi chú; tự lưu khi gõ."),
        &["note", "notes", "memo", "notepad", "jot", "write", "ghi chú", "ghi nhớ", "sổ tay", "viết"],
        false,
    ),
    command(
        CommandId::ManageAliases,
        text("Manage Aliases", "Give apps and commands short names that find them first."),
        text("Quản lý alias", "Đặt tên ngắn cho app và command để gõ là ra ngay."),
        &["alias", "shortcut", "nickname", "keyword", "tên tắt", "biệt danh", "phím tắt"],
        false,
    ),
    command(
        CommandId::Welcome,
        text("Welcome to Cast", "Set up shortcuts and permissions again, and see the main keys."),
        text("Chào mừng đến với Cast", "Cài lại phím tắt, quyền truy cập, và xem các phím chính."),
        &["welcome", "onboarding", "setup", "get started", "tour", "intro", "chào mừng", "hướng dẫn", "bắt đầu", "thiết lập"],
        false,
    ),
    command(
        CommandId::OpenSettings,
        text("cast Settings", "Open the launcher's settings."),
        text("Cài đặt cast", "Mở cài đặt của launcher."),
        &["preferences"],
        false,
    ),
    command(
        CommandId::CheckForUpdates,
        text("Check for Updates", "Install a newer Cast if one is out; Cast then reopens."),
        text("Kiểm tra cập nhật", "Cài bản Cast mới nếu có; Cast tự mở lại sau đó."),
        &["update", "upgrade", "new version", "release", "cập nhật", "nâng cấp", "phiên bản mới"],
        false,
    ),
    command(
        CommandId::ReloadConfig,
        text("Reload Config", "Read config.toml again after editing it by hand."),
        text("Tải lại cấu hình", "Đọc lại config.toml sau khi sửa tay."),
        &["reload", "refresh", "config", "settings", "cấu hình", "làm mới"],
        false,
    ),
    command(
        CommandId::QuitCast,
        text("Quit cast", "Quit the launcher; the hotkey stops working until you open it again."),
        text("Thoát cast", "Thoát launcher; phím tắt ngưng hoạt động tới khi mở lại."),
        &["exit"],
        false,
    ),
];
