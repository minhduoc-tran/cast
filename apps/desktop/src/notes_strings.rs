//! Text for the notes window per language: its labels, what shows when
//! there is nothing, and the words its dates are made of.

use cast_config::Language;

pub struct NotesStrings {
    /// The window's title (Mission Control, the Window menu).
    pub title: &'static str,
    pub search_placeholder: &'static str,
    /// The list's second line when the note is only a title.
    pub no_more_text: &'static str,
    /// A note with no title: in the list and in the title field.
    pub untitled: &'static str,
    /// Added to the title of the copy kept when another cast saved a note first.
    pub conflicted_copy: &'static str,
    /// The editor's text while the note is empty.
    pub editor_placeholder: &'static str,
    pub paste_image_failed: &'static str,
    /// The find bar over the note's text.
    pub find_placeholder: &'static str,
    pub replace_placeholder: &'static str,
    pub find_previous: &'static str,
    pub find_next: &'static str,
    pub replace_one: &'static str,
    pub replace_all: &'static str,
    pub close_find: &'static str,
    /// No note at all / none matching the search.
    pub no_notes: &'static str,
    pub no_results: &'static str,
    /// The toolbar buttons' tooltips.
    pub new_note_tooltip: &'static str,
    /// Moves the open note to the Trash.
    pub delete_tooltip: &'static str,
    /// The editor mode control's tooltips.
    pub mode_edit: &'static str,
    pub mode_split: &'static str,
    pub mode_preview: &'static str,
    /// A note with no text, in the preview.
    pub preview_empty: &'static str,
    /// The "/" menu's entries without a language or alert kind, in `QuickInsert::PLAIN` order.
    pub quick_insert_names: [&'static str; 20],
    /// The "/" menu's section headings, in `Section` order (basic, code, alerts), then the notes a `[[` lists,
    /// then the languages and the frameworks a "```" lists.
    pub quick_insert_sections: [&'static str; 6],
    /// The "```" menu's entry for a block with no language.
    pub plain_text_block: &'static str,
    /// What a code completion is: keyword, type, constant, builtin, name (a framework's word shows the
    /// framework's name).
    pub completion_kinds: [&'static str; 5],
    /// What a fence's `title=""` and `line=` do, beside them in the menu.
    pub fence_attribute_hints: [&'static str; 2],
    /// Alert titles, in `AlertKind::ALL` order: the "/" menu's entries and the preview's alert headings.
    pub alert_titles: [&'static str; 5],
    pub back_tooltip: &'static str,
    pub forward_tooltip: &'static str,
    /// "1 note", "3 notes".
    pub count_one: &'static str,
    pub count_many: &'static str,
    /// How long ago an edit was: "just now", "{} minutes ago" (one form,
    /// then many; `{}` is the number), "Yesterday", "{} days ago" (2 or more).
    pub just_now: &'static str,
    pub minutes_ago: [&'static str; 2],
    pub hours_ago: [&'static str; 2],
    pub yesterday: &'static str,
    pub days_ago: &'static str,
    /// A note's checklist progress, "{} of {}" (done, total).
    pub tasks_progress: &'static str,
    /// The navigation sidebar.
    pub all_notes: &'static str,
    pub notebooks: &'static str,
    pub inbox: &'static str,
    pub new_notebook_tooltip: &'static str,
    pub notebook_name_placeholder: &'static str,
    pub delete_notebook_tooltip: &'static str,
    pub new_sub_notebook_tooltip: &'static str,
    pub move_notebook_tooltip: &'static str,
    pub choose_icon: &'static str,
    /// The move list's first row: out of any notebook.
    pub top_level: &'static str,
    /// The Trash: its row in the navigation column, its list's name.
    pub trash: &'static str,
    /// The banner over a trashed note, and its buttons.
    pub in_trash: &'static str,
    pub restore: &'static str,
    pub delete_permanently: &'static str,
    pub empty_trash: &'static str,
    pub toggle_sidebar_tooltip: &'static str,
    pub hide_list_tooltip: &'static str,
    pub show_list_tooltip: &'static str,
    pub move_to_notebook_tooltip: &'static str,
    /// Pin and its toggle, the tooltips of the status and tag buttons.
    pub pin_tooltip: &'static str,
    pub unpin_tooltip: &'static str,
    pub status_tooltip: &'static str,
    pub add_tags_tooltip: &'static str,
    /// The sidebar's sections.
    pub status: &'static str,
    pub tags: &'static str,
    /// None, Active, On Hold, Completed, Dropped.
    pub status_names: [&'static str; 5],
    pub add_tags: &'static str,
    pub tag_filter_placeholder: &'static str,
    /// "Create “{}”" in the tag list; `{}` is the typed name.
    pub create_tag: &'static str,
    pub rename_tag_tooltip: &'static str,
    pub tag_colour: &'static str,
    pub delete_tag_tooltip: &'static str,
    pub remove_tag_tooltip: &'static str,
    /// The sidebar's "+" buttons and the name fields they open.
    pub new_status_tooltip: &'static str,
    pub new_tag_tooltip: &'static str,
    pub status_name_placeholder: &'static str,
    pub tag_name_placeholder: &'static str,
    /// A status row's buttons.
    pub rename_status_tooltip: &'static str,
    pub delete_status_tooltip: &'static str,
    /// January first; `None` writes the month as a number ("tháng 12").
    pub months: Option<[&'static str; 12]>,
    /// HUD when `notes-library.db` can't be opened.
    pub open_failed: &'static str,
    /// The delete alerts (see `delete_confirm_dialog`): their buttons, then each question and its detail; `{}` is
    /// the name of what goes (the number of notes, for the Trash).
    pub delete_button: &'static str,
    pub cancel_button: &'static str,
    pub ask_delete_notebook: &'static str,
    pub ask_delete_notebook_detail: &'static str,
    pub ask_delete_tag: &'static str,
    pub ask_delete_tag_detail: &'static str,
    pub ask_delete_status: &'static str,
    pub ask_delete_status_detail: &'static str,
    pub ask_move_to_trash: &'static str,
    pub ask_move_to_trash_detail: &'static str,
    pub ask_delete_permanently: &'static str,
    pub ask_empty_trash: &'static str,
    pub ask_empty_trash_detail: &'static str,
    pub cannot_undo: &'static str,
}

impl NotesStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn count(&self, count: usize) -> String {
        format!("{count} {}", if count == 1 { self.count_one } else { self.count_many })
    }

    pub fn minutes_ago(&self, minutes: i64) -> String {
        with_number(self.minutes_ago[usize::from(minutes != 1)], minutes)
    }

    pub fn hours_ago(&self, hours: i64) -> String {
        with_number(self.hours_ago[usize::from(hours != 1)], hours)
    }

    pub fn days_ago(&self, days: i64) -> String {
        with_number(self.days_ago, days)
    }

    /// "Create “x”".
    pub fn create_tag(&self, name: &str) -> String {
        self.create_tag.replacen("{}", name, 1)
    }

    pub fn tasks_progress(&self, done: usize, total: usize) -> String {
        self.tasks_progress.replacen("{}", &done.to_string(), 1).replacen("{}", &total.to_string(), 1)
    }
}

fn with_number(template: &str, number: i64) -> String {
    template.replacen("{}", &number.to_string(), 1)
}

static ENGLISH: NotesStrings = NotesStrings {
    title: "Notes",
    search_placeholder: "Search",
    no_more_text: "No additional text",
    untitled: "Untitled",
    conflicted_copy: "(conflicted copy)",
    editor_placeholder: "Start typing…",
    paste_image_failed: "Couldn’t insert the image. Paste it again in the open note.",
    find_placeholder: "Find in note",
    replace_placeholder: "Replace with",
    find_previous: "Previous",
    find_next: "Next",
    replace_one: "Replace",
    replace_all: "Replace All",
    close_find: "Close",
    no_notes: "No Notes",
    no_results: "No Results",
    new_note_tooltip: "New Note",
    delete_tooltip: "Move to Trash",
    mode_edit: "Edit",
    mode_split: "Split",
    mode_preview: "Preview",
    preview_empty: "Nothing to preview yet",
    quick_insert_names: [
        "Heading 1",
        "Heading 2",
        "Heading 3",
        "Heading 4",
        "Bulleted list",
        "Numbered list",
        "To-do list",
        "Quote",
        "Horizontal rule",
        "Table",
        "Link",
        "Note link",
        "Image",
        "Bold",
        "Italic",
        "Strikethrough",
        "Inline code",
        "Today's date",
        "Code block",
        "Mermaid diagram",
    ],
    quick_insert_sections: ["Basic formatting", "Code blocks", "Alerts", "Link to a note", "Language", "Framework"],
    plain_text_block: "Plain text",
    completion_kinds: ["keyword", "type", "constant", "function", "name"],
    fence_attribute_hints: ["File name in the header", "First line number"],
    alert_titles: ["Note", "Tip", "Important", "Warning", "Caution"],
    back_tooltip: "Back",
    forward_tooltip: "Forward",
    count_one: "note",
    count_many: "notes",
    just_now: "just now",
    minutes_ago: ["{} minute ago", "{} minutes ago"],
    hours_ago: ["{} hour ago", "{} hours ago"],
    yesterday: "Yesterday",
    days_ago: "{} days ago",
    tasks_progress: "{} of {}",
    all_notes: "All Notes",
    notebooks: "Notebooks",
    inbox: "Inbox",
    new_notebook_tooltip: "New Notebook",
    notebook_name_placeholder: "Notebook name",
    delete_notebook_tooltip: "Delete Notebook",
    new_sub_notebook_tooltip: "New Sub-notebook",
    move_notebook_tooltip: "Move to…",
    choose_icon: "Choose Icon",
    top_level: "Top Level",
    trash: "Trash",
    in_trash: "In Trash",
    restore: "Restore",
    delete_permanently: "Delete Permanently",
    empty_trash: "Empty Trash",
    toggle_sidebar_tooltip: "Toggle Sidebar",
    hide_list_tooltip: "Hide Note List",
    show_list_tooltip: "Show Note List",
    move_to_notebook_tooltip: "Move to Notebook",
    pin_tooltip: "Pin Note",
    unpin_tooltip: "Unpin Note",
    status_tooltip: "Change Status",
    add_tags_tooltip: "Add Tags",
    status: "Status",
    tags: "Tags",
    status_names: ["No Status", "Active", "On Hold", "Completed", "Dropped"],
    add_tags: "Add Tags",
    tag_filter_placeholder: "Find or create a tag",
    create_tag: "Create “{}”",
    rename_tag_tooltip: "Rename Tag",
    tag_colour: "Colour",
    delete_tag_tooltip: "Delete Tag",
    remove_tag_tooltip: "Remove Tag",
    new_status_tooltip: "New Status",
    new_tag_tooltip: "New Tag",
    status_name_placeholder: "Status name",
    tag_name_placeholder: "Tag name",
    rename_status_tooltip: "Rename Status",
    delete_status_tooltip: "Delete Status",
    months: Some([
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]),
    open_failed: "Couldn't open the notes",
    delete_button: "Delete",
    cancel_button: "Cancel",
    ask_delete_notebook: "Delete the notebook “{}”?",
    ask_delete_notebook_detail: "Its sub-notebooks are deleted with it, and their notes move to the Trash.",
    ask_delete_tag: "Delete the tag “{}”?",
    ask_delete_tag_detail: "It is removed from every note. The notes stay.",
    ask_delete_status: "Delete the status “{}”?",
    ask_delete_status_detail: "The notes that have it are left without a status.",
    ask_move_to_trash: "Move “{}” to the Trash?",
    ask_move_to_trash_detail: "You can restore it from the Trash.",
    ask_delete_permanently: "Delete “{}” permanently?",
    ask_empty_trash: "Empty the Trash?",
    ask_empty_trash_detail: "{} notes will be deleted permanently. This can't be undone.",
    cannot_undo: "This can't be undone.",
};

static VIETNAMESE: NotesStrings = NotesStrings {
    title: "Ghi chú",
    search_placeholder: "Tìm kiếm",
    no_more_text: "Không có văn bản bổ sung",
    untitled: "Chưa có tiêu đề",
    conflicted_copy: "(bản xung đột)",
    editor_placeholder: "Bắt đầu gõ…",
    paste_image_failed: "Chưa chèn được ảnh. Hãy dán lại vào ghi chú đang mở.",
    find_placeholder: "Tìm trong ghi chú",
    replace_placeholder: "Thay bằng",
    find_previous: "Trước",
    find_next: "Sau",
    replace_one: "Thay",
    replace_all: "Thay tất cả",
    close_find: "Đóng",
    no_notes: "Không có ghi chú",
    no_results: "Không có kết quả",
    new_note_tooltip: "Ghi chú mới",
    delete_tooltip: "Chuyển vào Thùng rác",
    mode_edit: "Soạn thảo",
    mode_split: "Chia đôi",
    mode_preview: "Xem trước",
    preview_empty: "Chưa có gì để xem trước",
    quick_insert_names: [
        "Tiêu đề 1",
        "Tiêu đề 2",
        "Tiêu đề 3",
        "Tiêu đề 4",
        "Danh sách dấu đầu dòng",
        "Danh sách đánh số",
        "Danh sách việc cần làm",
        "Trích dẫn",
        "Đường kẻ ngang",
        "Bảng",
        "Liên kết",
        "Liên kết tới note",
        "Hình ảnh",
        "In đậm",
        "In nghiêng",
        "Gạch ngang",
        "Mã trong dòng",
        "Ngày hôm nay",
        "Khối mã",
        "Sơ đồ Mermaid",
    ],
    quick_insert_sections: ["Định dạng cơ bản", "Khối mã", "Cảnh báo", "Liên kết tới note", "Ngôn ngữ", "Framework"],
    plain_text_block: "Văn bản thường",
    completion_kinds: ["từ khóa", "kiểu", "hằng", "hàm", "tên"],
    fence_attribute_hints: ["Tên file trên header", "Số dòng bắt đầu"],
    alert_titles: ["Ghi chú", "Mẹo", "Quan trọng", "Cảnh báo", "Thận trọng"],
    back_tooltip: "Quay lại",
    forward_tooltip: "Tiến tới",
    count_one: "ghi chú",
    count_many: "ghi chú",
    just_now: "vừa xong",
    minutes_ago: ["{} phút trước", "{} phút trước"],
    hours_ago: ["{} giờ trước", "{} giờ trước"],
    yesterday: "Hôm qua",
    days_ago: "{} ngày trước",
    tasks_progress: "{} trên {}",
    all_notes: "Tất cả ghi chú",
    notebooks: "Sổ tay",
    inbox: "Hộp thư đến",
    new_notebook_tooltip: "Sổ tay mới",
    notebook_name_placeholder: "Tên sổ tay",
    delete_notebook_tooltip: "Xoá sổ tay",
    new_sub_notebook_tooltip: "Sổ tay con mới",
    move_notebook_tooltip: "Chuyển đến…",
    choose_icon: "Chọn biểu tượng",
    top_level: "Cấp trên cùng",
    trash: "Thùng rác",
    in_trash: "Trong Thùng rác",
    restore: "Khôi phục",
    delete_permanently: "Xoá vĩnh viễn",
    empty_trash: "Dọn Thùng rác",
    toggle_sidebar_tooltip: "Ẩn/hiện thanh bên",
    hide_list_tooltip: "Ẩn danh sách note",
    show_list_tooltip: "Hiện danh sách note",
    move_to_notebook_tooltip: "Chuyển sang sổ tay",
    pin_tooltip: "Ghim ghi chú",
    unpin_tooltip: "Bỏ ghim",
    status_tooltip: "Đổi trạng thái",
    add_tags_tooltip: "Thêm thẻ",
    status: "Trạng thái",
    tags: "Thẻ",
    status_names: ["Không có", "Đang làm", "Tạm dừng", "Hoàn thành", "Đã bỏ"],
    add_tags: "Thêm thẻ",
    tag_filter_placeholder: "Tìm hoặc tạo thẻ",
    create_tag: "Tạo “{}”",
    rename_tag_tooltip: "Đổi tên thẻ",
    tag_colour: "Màu",
    delete_tag_tooltip: "Xoá thẻ",
    remove_tag_tooltip: "Gỡ thẻ",
    new_status_tooltip: "Trạng thái mới",
    new_tag_tooltip: "Thẻ mới",
    status_name_placeholder: "Tên trạng thái",
    tag_name_placeholder: "Tên thẻ",
    rename_status_tooltip: "Đổi tên trạng thái",
    delete_status_tooltip: "Xoá trạng thái",
    months: None,
    open_failed: "Không mở được ghi chú",
    delete_button: "Xoá",
    cancel_button: "Huỷ",
    ask_delete_notebook: "Xoá sổ tay “{}”?",
    ask_delete_notebook_detail: "Các sổ tay con bị xoá theo; ghi chú bên trong chuyển vào Thùng rác.",
    ask_delete_tag: "Xoá thẻ “{}”?",
    ask_delete_tag_detail: "Thẻ được gỡ khỏi mọi ghi chú; các ghi chú vẫn còn.",
    ask_delete_status: "Xoá trạng thái “{}”?",
    ask_delete_status_detail: "Các ghi chú đang có trạng thái này sẽ không còn trạng thái.",
    ask_move_to_trash: "Chuyển “{}” vào Thùng rác?",
    ask_move_to_trash_detail: "Có thể khôi phục lại từ Thùng rác.",
    ask_delete_permanently: "Xoá vĩnh viễn “{}”?",
    ask_empty_trash: "Dọn sạch Thùng rác?",
    ask_empty_trash_detail: "{} ghi chú sẽ bị xoá vĩnh viễn. Không thể hoàn tác.",
    cannot_undo: "Không thể hoàn tác.",
};
