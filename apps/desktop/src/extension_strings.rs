//! Texts around extensions (the optional plugins Cast can install).

use cast_config::Language;
use cast_engine::PluginOffer;

pub struct ExtensionStrings {
    pub settings_tab: &'static str,
    pub row_kind: &'static str,
    pub badge: &'static str,
    pub color_picker_description: &'static str,
    pub kill_process_description: &'static str,
    pub api_client_description: &'static str,
    pub image_editor_description: &'static str,
    pub notch_description: &'static str,
    pub not_installed: &'static str,
    pub installed: &'static str,
    pub open: &'static str,
    pub update: &'static str,
    pub uninstall: &'static str,
    /// After the first ⌃X, and after the first click in Settings.
    pub confirm_key: &'static str,
    pub confirm_click: &'static str,
    pub uninstall_note: &'static str,
    pub none_available: &'static str,
    pub hud_updated: &'static str,
    pub hud_update_failed: &'static str,
    pub install_failed: &'static str,
    /// Something else has the extension's name in the Cast Plugins folder.
    pub install_exists: &'static str,
    pub hud_uninstalled: &'static str,
    pub hud_uninstall_failed: &'static str,
}

impl ExtensionStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn description(&self, extension: PluginOffer) -> &'static str {
        match extension.bundle_id.rsplit('.').next() {
            Some("color-picker") => self.color_picker_description,
            Some("kill-process") => self.kill_process_description,
            Some("api-client") => self.api_client_description,
            Some("image-editor") => self.image_editor_description,
            Some("notch") => self.notch_description,
            _ => "",
        }
    }
}

const VIETNAMESE: ExtensionStrings = ExtensionStrings {
    settings_tab: "Tiện ích",
    row_kind: "Tiện ích",
    badge: "TIỆN ÍCH",
    color_picker_description: "Lấy màu ở bất kỳ đâu trên màn hình, sao chép mã HEX, RGB hoặc HSL và lưu vào bảng màu.",
    kill_process_description: "Tìm ứng dụng hoặc tiến trình đang ngốn CPU, RAM rồi thoát hoặc buộc thoát nó.",
    api_client_description: "Quản lý và kiểm thử HTTP, GraphQL, gRPC và WebSocket theo dự án và môi trường.",
    image_editor_description: "Vẽ, ghi chú, che thông tin, cắt và thêm nền cho ảnh chụp màn hình hoặc ảnh có sẵn.",
    notch_description: "Hẹn giờ tập trung, giữ tệp, xem pin và limit Codex trên tai thỏ hoặc viên thuốc đầu màn hình.",
    not_installed: "Chưa cài",
    installed: "Đã cài",
    open: "Mở",
    update: "Cập nhật",
    uninstall: "Gỡ cài đặt",
    confirm_key: "Nhấn ⌃X lần nữa để gỡ",
    confirm_click: "Bấm lần nữa để gỡ",
    uninstall_note: "Khi gỡ, tiện ích được chuyển vào Thùng rác. Dữ liệu đã lưu vẫn còn cho lần cài sau.",
    none_available: "Chưa có tiện ích nào cho máy này",
    hud_updated: "Đã cập nhật tiện ích",
    hud_update_failed: "Không cập nhật được tiện ích",
    install_failed: "Không cài được tiện ích",
    install_exists: "Đã có ứng dụng trùng tên trong Cast Plugins",
    hud_uninstalled: "Đã gỡ tiện ích",
    hud_uninstall_failed: "Không gỡ được tiện ích",
};

const ENGLISH: ExtensionStrings = ExtensionStrings {
    settings_tab: "Extensions",
    row_kind: "Extension",
    badge: "EXTENSION",
    color_picker_description: "Pick a color anywhere on screen, copy its HEX, RGB or HSL value, and save it to a palette.",
    kill_process_description: "Find the app or background process using the most CPU or memory, then quit or force quit it.",
    api_client_description: "Organize HTTP, GraphQL, gRPC and WebSocket requests by project and environment.",
    image_editor_description: "Draw on, annotate, redact and crop a screenshot or image, and put it on a background.",
    notch_description: "Focus timer, file shelf, battery and Codex limits at the notch, or in a pill at the top of the screen.",
    not_installed: "Not installed",
    installed: "Installed",
    open: "Open",
    update: "Update",
    uninstall: "Uninstall",
    confirm_key: "Press ⌃X again to uninstall",
    confirm_click: "Click again to uninstall",
    uninstall_note: "Uninstalling moves the extension to the Trash. Its saved data is kept for the next install.",
    none_available: "No extensions are available for this Mac",
    hud_updated: "Extension updated",
    hud_update_failed: "Couldn't update the extension",
    install_failed: "Couldn't install the extension",
    install_exists: "An app with this name is already in Cast Plugins",
    hud_uninstalled: "Extension uninstalled",
    hud_uninstall_failed: "Couldn't uninstall the extension",
};
