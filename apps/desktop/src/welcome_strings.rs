//! Text for the welcome card shown on first launch (and by the `Welcome to
//! Cast` command), per language.

use cast_config::Language;

pub struct WelcomeStrings {
    pub welcome_title: &'static str,
    pub welcome_body: &'static str,
    pub language: &'static str,

    pub shortcuts_title: &'static str,
    pub shortcuts_body: &'static str,
    pub open_cast: &'static str,
    pub clipboard_history: &'static str,
    pub spotlight_tip: &'static str,

    pub permissions_title: &'static str,
    pub permissions_body: &'static str,
    pub accessibility: &'static str,
    pub accessibility_note: &'static str,
    pub allow: &'static str,
    pub allowed: &'static str,
    pub open_at_login: &'static str,
    pub open_at_login_note: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub needs_approval: &'static str,
    pub login_unavailable: &'static str,
    pub asked_later: &'static str,

    pub ready_title: &'static str,
    pub ready_body: &'static str,
    pub tip_toggle: &'static str,
    pub tip_clipboard: &'static str,
    pub tip_actions: &'static str,
    pub tip_prefixes: &'static str,
    pub tip_settings: &'static str,
    pub tip_back: &'static str,

    pub back: &'static str,
    pub next: &'static str,
    pub start: &'static str,
    pub skip: &'static str,
}

impl WelcomeStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

static ENGLISH: WelcomeStrings = WelcomeStrings {
    welcome_title: "Welcome to Cast",
    welcome_body: "Apps, files, clipboard, emoji and quick commands, a shortcut away.\nA minute to set it up.",
    language: "Language",

    shortcuts_title: "Your shortcuts",
    shortcuts_body: "Press one from any app to bring Cast up.",
    open_cast: "Open Cast",
    clipboard_history: "Clipboard history",
    spotlight_tip: "Want ⌘ Space? Turn off Spotlight's shortcut first, in System Settings → Keyboard → Keyboard Shortcuts → Spotlight.",

    permissions_title: "Permissions",
    permissions_body: "Cast only asks for what it uses.",
    accessibility: "Accessibility",
    accessibility_note: "Pastes clips, emoji and answers into the app you were in.",
    allow: "Allow…",
    allowed: "Allowed",
    open_at_login: "Open at login",
    open_at_login_note: "Cast starts with your Mac, ready behind its shortcut.",
    on: "On",
    off: "Off",
    needs_approval: "Allow it in Login Items",
    login_unavailable: "Only for the installed app",
    asked_later: "Camera and folders are asked for the first time you use them.",

    ready_title: "You're all set",
    ready_body: "A few keys worth remembering:",
    tip_toggle: "Open or hide Cast",
    tip_clipboard: "Clipboard history",
    tip_actions: "Actions on the selected item",
    tip_prefixes: "Search only apps, files, folders or recent",
    tip_settings: "Settings",
    tip_back: "Back, or hide",

    back: "Back",
    next: "Continue",
    start: "Start using Cast",
    skip: "Skip",
};

static VIETNAMESE: WelcomeStrings = WelcomeStrings {
    welcome_title: "Chào mừng đến với Cast",
    welcome_body: "App, tệp, clipboard, emoji và lệnh nhanh, chỉ cách một phím tắt.\nMất một phút để cài đặt.",
    language: "Ngôn ngữ",

    shortcuts_title: "Phím tắt của bạn",
    shortcuts_body: "Bấm ở bất kỳ app nào để gọi Cast lên.",
    open_cast: "Mở Cast",
    clipboard_history: "Lịch sử clipboard",
    spotlight_tip: "Muốn dùng ⌘ Space? Tắt phím tắt của Spotlight trước, trong Cài đặt hệ thống → Bàn phím → Phím tắt → Spotlight.",

    permissions_title: "Quyền truy cập",
    permissions_body: "Cast chỉ xin những quyền nó dùng.",
    accessibility: "Trợ năng",
    accessibility_note: "Để dán clip, emoji và kết quả vào app bạn đang dùng.",
    allow: "Cho phép…",
    allowed: "Đã cho phép",
    open_at_login: "Mở khi đăng nhập",
    open_at_login_note: "Cast chạy cùng máy, sẵn sàng sau phím tắt.",
    on: "Bật",
    off: "Tắt",
    needs_approval: "Cho phép trong Mục đăng nhập",
    login_unavailable: "Chỉ khi đã cài app",
    asked_later: "Camera và thư mục sẽ được hỏi khi bạn dùng lần đầu.",

    ready_title: "Xong rồi!",
    ready_body: "Vài phím nên nhớ:",
    tip_toggle: "Mở hoặc ẩn Cast",
    tip_clipboard: "Lịch sử clipboard",
    tip_actions: "Thao tác với mục đang chọn",
    tip_prefixes: "Chỉ tìm app, tệp, thư mục hoặc gần đây",
    tip_settings: "Cài đặt",
    tip_back: "Quay lại, hoặc ẩn",

    back: "Quay lại",
    next: "Tiếp tục",
    start: "Bắt đầu dùng Cast",
    skip: "Bỏ qua",
};
