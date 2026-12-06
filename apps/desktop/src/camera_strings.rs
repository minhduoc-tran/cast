//! Text for the camera window per language: its actions (footer and ⌘K
//! list), what shows instead of the video (no access, no camera) and the
//! HUD after a photo.

use cast_config::Language;

pub struct CameraStrings {
    /// The actions, in the footer and the ⌘K list.
    pub copy_photo: &'static str,
    pub save_photo: &'static str,
    pub mirror: &'static str,
    pub switch_camera: &'static str,
    pub back: &'static str,
    /// The footer's ⌘K.
    pub actions: &'static str,
    /// Instead of the video.
    pub starting: &'static str,
    pub asking: &'static str,
    pub denied: &'static str,
    pub denied_hint: &'static str,
    pub no_camera: &'static str,
    pub failed: &'static str,
    /// Enter while access is off: opens Privacy & Security → Camera.
    pub open_privacy: &'static str,
    /// HUD after a photo.
    pub photo_copied: &'static str,
    pub photo_saved: &'static str,
    pub photo_failed: &'static str,
    /// The file name before the date: "Cast Photo 2026-12-06 at 20.51.03.jpg".
    pub file_prefix: &'static str,
    pub file_at: &'static str,
}

impl CameraStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }
}

const ENGLISH: CameraStrings = CameraStrings {
    copy_photo: "Copy Photo",
    save_photo: "Save to Desktop",
    mirror: "Mirror",
    switch_camera: "Switch Camera",
    back: "Back",
    actions: "Actions",
    starting: "Starting the camera…",
    asking: "Allow camera access in the dialog macOS shows.",
    denied: "cast can't use the camera.",
    denied_hint: "Turn it on in System Settings → Privacy & Security → Camera (for the app cast runs from).",
    no_camera: "No camera found.",
    failed: "Couldn't start the camera",
    open_privacy: "Open Privacy Settings",
    photo_copied: "Photo copied",
    photo_saved: "Photo saved to Desktop",
    photo_failed: "Couldn't take the photo",
    file_prefix: "Cast Photo",
    file_at: "at",
};

const VIETNAMESE: CameraStrings = CameraStrings {
    copy_photo: "Copy ảnh",
    save_photo: "Lưu ra Desktop",
    mirror: "Lật hình",
    switch_camera: "Đổi camera",
    back: "Quay lại",
    actions: "Thao tác",
    starting: "Đang bật camera…",
    asking: "Cho phép dùng camera trong hộp thoại macOS vừa hiện.",
    denied: "cast chưa được dùng camera.",
    denied_hint: "Bật trong System Settings → Privacy & Security → Camera (cho app đang chạy cast).",
    no_camera: "Không tìm thấy camera nào.",
    failed: "Không bật được camera",
    open_privacy: "Mở cài đặt quyền",
    photo_copied: "Đã copy ảnh",
    photo_saved: "Đã lưu ảnh vào Desktop",
    photo_failed: "Không chụp được ảnh",
    file_prefix: "Ảnh cast",
    file_at: "lúc",
};
