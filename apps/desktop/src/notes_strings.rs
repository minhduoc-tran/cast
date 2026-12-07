//! Text for the notes window per language: its labels, what shows when
//! there is nothing, and the words its dates are made of.

use cast_config::Language;

pub struct NotesStrings {
    /// The window's title (Mission Control, the Window menu).
    pub title: &'static str,
    pub search_placeholder: &'static str,
    /// An empty note's title in the list.
    pub new_note: &'static str,
    /// The list's second line when the note is only a title.
    pub no_more_text: &'static str,
    /// The editor's text while the note is empty.
    pub editor_placeholder: &'static str,
    /// No note at all / none matching the search.
    pub no_notes: &'static str,
    pub no_results: &'static str,
    /// The toolbar buttons' tooltips.
    pub new_note_tooltip: &'static str,
    pub delete_tooltip: &'static str,
    /// "1 note", "3 notes".
    pub count_one: &'static str,
    pub count_many: &'static str,
    /// The list's date for a note edited the day before.
    pub yesterday: &'static str,
    /// Sunday first.
    pub weekdays: [&'static str; 7],
    /// January first; `None` writes the month as a number ("tháng 12").
    pub months: Option<[&'static str; 12]>,
    /// HUD when `notes.db` can't be opened.
    pub open_failed: &'static str,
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
}

static ENGLISH: NotesStrings = NotesStrings {
    title: "Notes",
    search_placeholder: "Search",
    new_note: "New Note",
    no_more_text: "No additional text",
    editor_placeholder: "Start typing…",
    no_notes: "No Notes",
    no_results: "No Results",
    new_note_tooltip: "New Note",
    delete_tooltip: "Delete Note",
    count_one: "note",
    count_many: "notes",
    yesterday: "Yesterday",
    weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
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
};

static VIETNAMESE: NotesStrings = NotesStrings {
    title: "Ghi chú",
    search_placeholder: "Tìm kiếm",
    new_note: "Ghi chú mới",
    no_more_text: "Không có văn bản bổ sung",
    editor_placeholder: "Bắt đầu gõ…",
    no_notes: "Không có ghi chú",
    no_results: "Không có kết quả",
    new_note_tooltip: "Ghi chú mới",
    delete_tooltip: "Xoá ghi chú",
    count_one: "ghi chú",
    count_many: "ghi chú",
    yesterday: "Hôm qua",
    weekdays: ["Chủ nhật", "Thứ hai", "Thứ ba", "Thứ tư", "Thứ năm", "Thứ sáu", "Thứ bảy"],
    months: None,
    open_failed: "Không mở được ghi chú",
};
