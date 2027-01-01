import Foundation

/// Everything the window says, in the language Cast is set to. `{}` stands for a name or number.
struct Strings {
    let title: String
    let searchPlaceholder: String
    let noMoreText: String
    let untitled: String
    let conflictedCopy: String
    let editorPlaceholder: String
    let pasteImageFailed: String
    let saveFailed: String
    let findPlaceholder: String
    let replacePlaceholder: String
    let findPrevious: String
    let findNext: String
    let replaceOne: String
    let replaceAll: String
    let closeFind: String
    let noNotes: String
    let noResults: String
    let newNoteTooltip: String
    let deleteTooltip: String
    let modeEdit: String
    let modeSplit: String
    let modePreview: String
    let previewEmpty: String
    let quickInsertNames: [String]
    let quickInsertSections: [String]
    let plainTextBlock: String
    let completionKinds: [String]
    let fenceAttributeHints: [String]
    let alertTitles: [String]
    let backTooltip: String
    let forwardTooltip: String
    let countOne: String
    let countMany: String
    let justNow: String
    let minutesAgo: [String]
    let hoursAgo: [String]
    let yesterday: String
    let daysAgo: String
    let tasksProgress: String
    let words: [String]
    let allNotes: String
    let notebooks: String
    let inbox: String
    let newNotebookTooltip: String
    let notebookNamePlaceholder: String
    let deleteNotebookTooltip: String
    let newSubNotebookTooltip: String
    let moveNotebookTooltip: String
    let chooseIcon: String
    let topLevel: String
    let trash: String
    let inTrash: String
    let restore: String
    let deletePermanently: String
    let emptyTrash: String
    let toggleSidebarTooltip: String
    let hideListTooltip: String
    let showListTooltip: String
    let moveToNotebookTooltip: String
    let pinTooltip: String
    let unpinTooltip: String
    let statusTooltip: String
    let addTagsTooltip: String
    let status: String
    let tags: String
    let statusNames: [String]
    let addTags: String
    let tagFilterPlaceholder: String
    let createTag: String
    let renameTagTooltip: String
    let tagColour: String
    let deleteTagTooltip: String
    let removeTagTooltip: String
    let newStatusTooltip: String
    let newTagTooltip: String
    let statusNamePlaceholder: String
    let tagNamePlaceholder: String
    let renameStatusTooltip: String
    let deleteStatusTooltip: String
    let alignLeft: String
    let alignCenter: String
    let alignRight: String
    let addRow: String
    let addColumn: String
    let addRowAbove: String
    let addColumnBefore: String
    let deleteRow: String
    let deleteColumn: String
    let renameNotebook: String
    let filterBy: String
    let copyCode: String
    let copySource: String
    let copyPicture: String
    let diagramNames: [String]
    let clearFilter: String
    let months: [String]?
    let openFailed: String
    let deleteButton: String
    let cancelButton: String
    let askDeleteNotebook: String
    let askDeleteNotebookDetail: String
    let askDeleteTag: String
    let askDeleteTagDetail: String
    let askDeleteStatus: String
    let askDeleteStatusDetail: String
    let askMoveToTrash: String
    let askMoveToTrashDetail: String
    let askDeletePermanently: String
    let askEmptyTrash: String
    let askEmptyTrashDetail: String
    let cannotUndo: String

    func count(_ count: Int) -> String { "\(count) \(count == 1 ? countOne : countMany)" }
    func fill(_ template: String, _ values: CustomStringConvertible...) -> String {
        values.reduce(template) { text, value in
            guard let gap = text.range(of: "{}") else { return text }
            return text.replacingCharacters(in: gap, with: value.description)
        }
    }
}

extension Strings {
    static let english = Strings(
        title: "Notes",
        searchPlaceholder: "Search",
        noMoreText: "No additional text",
        untitled: "Untitled",
        conflictedCopy: "(conflicted copy)",
        editorPlaceholder: "Start typing…",
        pasteImageFailed: "Couldn’t insert the image. Paste it again in the open note.",
        saveFailed: "Couldn’t save this note, so it stays open. Cast tries again by itself.",
        findPlaceholder: "Find in note",
        replacePlaceholder: "Replace with",
        findPrevious: "Previous",
        findNext: "Next",
        replaceOne: "Replace",
        replaceAll: "Replace All",
        closeFind: "Close",
        noNotes: "No Notes",
        noResults: "No Results",
        newNoteTooltip: "New Note",
        deleteTooltip: "Move to Trash",
        modeEdit: "Edit",
        modeSplit: "Split",
        modePreview: "Preview",
        previewEmpty: "Nothing to preview yet",
        quickInsertNames: ["Heading 1", "Heading 2", "Heading 3", "Heading 4", "Bulleted list", "Numbered list", "To-do list", "Quote", "Horizontal rule", "Table", "Link", "Note link", "Image", "Bold", "Italic", "Strikethrough", "Inline code", "Today's date", "Code block", "Mermaid diagram"],
        quickInsertSections: ["Basic formatting", "Code blocks", "Alerts", "Link to a note", "Language", "Framework", "Mermaid diagrams"],
        plainTextBlock: "Plain text",
        completionKinds: ["keyword", "type", "constant", "function", "name"],
        fenceAttributeHints: ["File name in the header", "First line number"],
        alertTitles: ["Note", "Tip", "Important", "Warning", "Caution"],
        backTooltip: "Back",
        forwardTooltip: "Forward",
        countOne: "note",
        countMany: "notes",
        justNow: "just now",
        minutesAgo: ["{} minute ago", "{} minutes ago"],
        hoursAgo: ["{} hour ago", "{} hours ago"],
        yesterday: "Yesterday",
        daysAgo: "{} days ago",
        tasksProgress: "{} of {}",
        words: ["{} word", "{} words"],
        allNotes: "All Notes",
        notebooks: "Notebooks",
        inbox: "Inbox",
        newNotebookTooltip: "New Notebook",
        notebookNamePlaceholder: "Notebook name",
        deleteNotebookTooltip: "Delete Notebook",
        newSubNotebookTooltip: "New Sub-notebook",
        moveNotebookTooltip: "Move to…",
        chooseIcon: "Choose Icon",
        topLevel: "Top Level",
        trash: "Trash",
        inTrash: "In Trash",
        restore: "Restore",
        deletePermanently: "Delete Permanently",
        emptyTrash: "Empty Trash",
        toggleSidebarTooltip: "Toggle Sidebar",
        hideListTooltip: "Hide Note List",
        showListTooltip: "Show Note List",
        moveToNotebookTooltip: "Move to Notebook",
        pinTooltip: "Pin Note",
        unpinTooltip: "Unpin Note",
        statusTooltip: "Change Status",
        addTagsTooltip: "Add Tags",
        status: "Status",
        tags: "Tags",
        statusNames: ["No Status", "Active", "On Hold", "Completed", "Dropped"],
        addTags: "Add Tags",
        tagFilterPlaceholder: "Find or create a tag",
        createTag: "Create “{}”",
        renameTagTooltip: "Rename Tag",
        tagColour: "Colour",
        deleteTagTooltip: "Delete Tag",
        removeTagTooltip: "Remove Tag",
        newStatusTooltip: "New Status",
        newTagTooltip: "New Tag",
        statusNamePlaceholder: "Status name",
        tagNamePlaceholder: "Tag name",
        renameStatusTooltip: "Rename Status",
        deleteStatusTooltip: "Delete Status",
        alignLeft: "Align Left",
        alignCenter: "Center",
        alignRight: "Align Right",
        addRow: "Add Row Below",
        addColumn: "Add Column After",
        addRowAbove: "Add Row Above",
        addColumnBefore: "Add Column Before",
        deleteRow: "Delete Row",
        deleteColumn: "Delete Column",
        renameNotebook: "Rename Notebook",
        filterBy: "Show Only “{}”",
        copyCode: "Copy Code",
        copySource: "Copy Mermaid Source",
        copyPicture: "Copy Picture",
        diagramNames: ["Flowchart", "Sequence diagram", "Class diagram", "State diagram", "Entity relationship diagram", "Pie chart", "Gantt chart", "Mind map"],
        clearFilter: "Show All Notes",
        months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        openFailed: "Couldn't open the notes",
        deleteButton: "Delete",
        cancelButton: "Cancel",
        askDeleteNotebook: "Delete the notebook “{}”?",
        askDeleteNotebookDetail: "Its sub-notebooks are deleted with it, and their notes move to the Trash.",
        askDeleteTag: "Delete the tag “{}”?",
        askDeleteTagDetail: "It is removed from every note. The notes stay.",
        askDeleteStatus: "Delete the status “{}”?",
        askDeleteStatusDetail: "The notes that have it are left without a status.",
        askMoveToTrash: "Move “{}” to the Trash?",
        askMoveToTrashDetail: "You can restore it from the Trash.",
        askDeletePermanently: "Delete “{}” permanently?",
        askEmptyTrash: "Empty the Trash?",
        askEmptyTrashDetail: "{} notes will be deleted permanently. This can't be undone.",
        cannotUndo: "This can't be undone."
    )

    static let vietnamese = Strings(
        title: "Ghi chú",
        searchPlaceholder: "Tìm kiếm",
        noMoreText: "Không có văn bản bổ sung",
        untitled: "Chưa có tiêu đề",
        conflictedCopy: "(bản xung đột)",
        editorPlaceholder: "Bắt đầu gõ…",
        pasteImageFailed: "Chưa chèn được ảnh. Hãy dán lại vào ghi chú đang mở.",
        saveFailed: "Chưa lưu được ghi chú này nên vẫn giữ nó mở. Cast sẽ tự thử lại.",
        findPlaceholder: "Tìm trong ghi chú",
        replacePlaceholder: "Thay bằng",
        findPrevious: "Trước",
        findNext: "Sau",
        replaceOne: "Thay",
        replaceAll: "Thay tất cả",
        closeFind: "Đóng",
        noNotes: "Không có ghi chú",
        noResults: "Không có kết quả",
        newNoteTooltip: "Ghi chú mới",
        deleteTooltip: "Chuyển vào Thùng rác",
        modeEdit: "Soạn thảo",
        modeSplit: "Chia đôi",
        modePreview: "Xem trước",
        previewEmpty: "Chưa có gì để xem trước",
        quickInsertNames: ["Tiêu đề 1", "Tiêu đề 2", "Tiêu đề 3", "Tiêu đề 4", "Danh sách dấu đầu dòng", "Danh sách đánh số", "Danh sách việc cần làm", "Trích dẫn", "Đường kẻ ngang", "Bảng", "Liên kết", "Liên kết tới note", "Hình ảnh", "In đậm", "In nghiêng", "Gạch ngang", "Mã trong dòng", "Ngày hôm nay", "Khối mã", "Sơ đồ Mermaid"],
        quickInsertSections: ["Định dạng cơ bản", "Khối mã", "Cảnh báo", "Liên kết tới note", "Ngôn ngữ", "Framework", "Sơ đồ Mermaid"],
        plainTextBlock: "Văn bản thường",
        completionKinds: ["từ khóa", "kiểu", "hằng", "hàm", "tên"],
        fenceAttributeHints: ["Tên file trên header", "Số dòng bắt đầu"],
        alertTitles: ["Ghi chú", "Mẹo", "Quan trọng", "Cảnh báo", "Thận trọng"],
        backTooltip: "Quay lại",
        forwardTooltip: "Tiến tới",
        countOne: "ghi chú",
        countMany: "ghi chú",
        justNow: "vừa xong",
        minutesAgo: ["{} phút trước", "{} phút trước"],
        hoursAgo: ["{} giờ trước", "{} giờ trước"],
        yesterday: "Hôm qua",
        daysAgo: "{} ngày trước",
        tasksProgress: "{} trên {}",
        words: ["{} chữ", "{} chữ"],
        allNotes: "Tất cả ghi chú",
        notebooks: "Sổ tay",
        inbox: "Hộp thư đến",
        newNotebookTooltip: "Sổ tay mới",
        notebookNamePlaceholder: "Tên sổ tay",
        deleteNotebookTooltip: "Xoá sổ tay",
        newSubNotebookTooltip: "Sổ tay con mới",
        moveNotebookTooltip: "Chuyển đến…",
        chooseIcon: "Chọn biểu tượng",
        topLevel: "Cấp trên cùng",
        trash: "Thùng rác",
        inTrash: "Trong Thùng rác",
        restore: "Khôi phục",
        deletePermanently: "Xoá vĩnh viễn",
        emptyTrash: "Dọn Thùng rác",
        toggleSidebarTooltip: "Ẩn/hiện thanh bên",
        hideListTooltip: "Ẩn danh sách note",
        showListTooltip: "Hiện danh sách note",
        moveToNotebookTooltip: "Chuyển sang sổ tay",
        pinTooltip: "Ghim ghi chú",
        unpinTooltip: "Bỏ ghim",
        statusTooltip: "Đổi trạng thái",
        addTagsTooltip: "Thêm thẻ",
        status: "Trạng thái",
        tags: "Thẻ",
        statusNames: ["Không có", "Đang làm", "Tạm dừng", "Hoàn thành", "Đã bỏ"],
        addTags: "Thêm thẻ",
        tagFilterPlaceholder: "Tìm hoặc tạo thẻ",
        createTag: "Tạo “{}”",
        renameTagTooltip: "Đổi tên thẻ",
        tagColour: "Màu",
        deleteTagTooltip: "Xoá thẻ",
        removeTagTooltip: "Gỡ thẻ",
        newStatusTooltip: "Trạng thái mới",
        newTagTooltip: "Thẻ mới",
        statusNamePlaceholder: "Tên trạng thái",
        tagNamePlaceholder: "Tên thẻ",
        renameStatusTooltip: "Đổi tên trạng thái",
        deleteStatusTooltip: "Xoá trạng thái",
        alignLeft: "Căn trái",
        alignCenter: "Căn giữa",
        alignRight: "Căn phải",
        addRow: "Thêm hàng bên dưới",
        addColumn: "Thêm cột bên phải",
        addRowAbove: "Thêm hàng bên trên",
        addColumnBefore: "Thêm cột bên trái",
        deleteRow: "Xoá hàng",
        deleteColumn: "Xoá cột",
        renameNotebook: "Đổi tên sổ tay",
        filterBy: "Lọc theo “{}”",
        copyCode: "Sao chép mã",
        copySource: "Sao chép mã Mermaid",
        copyPicture: "Sao chép ảnh",
        diagramNames: ["Lưu đồ", "Sơ đồ tuần tự", "Sơ đồ lớp", "Sơ đồ trạng thái", "Sơ đồ quan hệ dữ liệu", "Biểu đồ tròn", "Biểu đồ Gantt", "Sơ đồ tư duy"],
        clearFilter: "Bỏ lọc",
        months: nil,
        openFailed: "Không mở được ghi chú",
        deleteButton: "Xoá",
        cancelButton: "Huỷ",
        askDeleteNotebook: "Xoá sổ tay “{}”?",
        askDeleteNotebookDetail: "Các sổ tay con bị xoá theo; ghi chú bên trong chuyển vào Thùng rác.",
        askDeleteTag: "Xoá thẻ “{}”?",
        askDeleteTagDetail: "Thẻ được gỡ khỏi mọi ghi chú; các ghi chú vẫn còn.",
        askDeleteStatus: "Xoá trạng thái “{}”?",
        askDeleteStatusDetail: "Các ghi chú đang có trạng thái này sẽ không còn trạng thái.",
        askMoveToTrash: "Chuyển “{}” vào Thùng rác?",
        askMoveToTrashDetail: "Có thể khôi phục lại từ Thùng rác.",
        askDeletePermanently: "Xoá vĩnh viễn “{}”?",
        askEmptyTrash: "Dọn sạch Thùng rác?",
        askEmptyTrashDetail: "{} ghi chú sẽ bị xoá vĩnh viễn. Không thể hoàn tác.",
        cannotUndo: "Không thể hoàn tác."
    )
}
