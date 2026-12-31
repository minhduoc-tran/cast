# Cho AI ghi chú vào Cast Notes (MCP)

`Cast.app` có kèm `cast-mcp`, một [MCP server](https://modelcontextprotocol.io) chạy qua stdio. Cài một lần là
Claude Code, Claude Desktop và Codex (CLI lẫn desktop) có thể **tạo, sửa, tìm và đọc** ghi chú trong Quick
Notes. AI chỉ xoá được vào Thùng rác, luôn lấy lại được.

Mục lục:
1. [Chuẩn bị](#1-chuẩn-bị)
2. [Claude Code](#2-claude-code)
3. [Claude Desktop](#3-claude-desktop)
4. [Codex CLI và Codex desktop](#4-codex-cli-và-codex-desktop)
5. [Dùng thử](#5-dùng-thử)
6. [Gỡ lỗi](#6-gỡ-lỗi)
7. [Gỡ cài đặt](#7-gỡ-cài-đặt)

---

## 1. Chuẩn bị

**Bước 1.1 — Cài hoặc cập nhật Cast lên 0.1.15 trở lên**

```bash
brew update && brew upgrade --cask cast     # đã cài rồi
brew install --cask minhduoc-tran/tap/cast  # chưa cài
```

**Bước 1.2 — Kiểm tra có `cast-mcp`**

```bash
ls -la /Applications/Cast.app/Contents/MacOS/cast-mcp
```

Thấy file (khoảng 5 MB) là được. Từ đây trở đi, đường dẫn của server luôn là:

```
/Applications/Cast.app/Contents/MacOS/cast-mcp
```

**Bước 1.3 — Mở Quick Notes ít nhất một lần** (không bắt buộc). Nếu chưa có `notes-library.db`, `cast-mcp`
cũng tự tạo, và tự chép ghi chú từ `notes.db` cũ sang như app.

---

## 2. Claude Code

**Bước 2.1 — Thêm server** (cho mọi thư mục, `-s user`):

```bash
claude mcp add cast -s user -- /Applications/Cast.app/Contents/MacOS/cast-mcp
```

**Bước 2.2 — Kiểm tra**

```bash
claude mcp list
```

Phải thấy dòng `cast: /Applications/Cast.app/Contents/MacOS/cast-mcp - ✔ Connected`.

**Bước 2.3 — Mở một phiên Claude Code mới** (phiên đang chạy không tự nhận). Trong phiên, gõ `/mcp` để xem
`cast` và 15 công cụ của nó.

---

## 3. Claude Desktop

**Bước 3.1 — Mở file cấu hình:** Claude Desktop → **Settings** → **Developer** → **Edit Config**. File nằm ở:

```
~/Library/Application Support/Claude/claude_desktop_config.json
```

**Bước 3.2 — Thêm `cast` vào `mcpServers`.** Nếu file chưa có `mcpServers`, thêm nguyên khối; nếu đã có server
khác, chỉ thêm mục `"cast"` vào trong (nhớ dấu phẩy giữa các mục):

```json
{
  "mcpServers": {
    "cast": {
      "command": "/Applications/Cast.app/Contents/MacOS/cast-mcp",
      "args": []
    }
  }
}
```

Giữ nguyên các khoá khác đang có trong file (ví dụ `preferences`).

**Bước 3.3 — Thoát hẳn Claude Desktop (⌘Q) rồi mở lại.** Đóng cửa sổ thôi là chưa đủ.

**Bước 3.4 — Kiểm tra:** ở ô chat, bấm nút công cụ (biểu tượng thanh trượt / "Search and tools") → thấy **cast**
với các công cụ `create_note`, `search_notes`… Lần đầu AI gọi công cụ, Claude Desktop hỏi cho phép: chọn
**Allow** (hoặc *Always allow*).

---

## 4. Codex CLI và Codex desktop

Codex CLI và Codex desktop đọc **chung** file `~/.codex/config.toml`, nên chỉ cần thêm một lần.

**Cách A — bằng lệnh** (nếu có lệnh `codex` trong Terminal):

```bash
codex mcp add cast -- /Applications/Cast.app/Contents/MacOS/cast-mcp
codex mcp list        # kiểm tra
```

**Cách B — sửa file:** mở `~/.codex/config.toml`, thêm vào cuối:

```toml
[mcp_servers.cast]
command = "/Applications/Cast.app/Contents/MacOS/cast-mcp"
args = []
```

Không trùng tên với mục `[mcp_servers.…]` đã có.

**Bước 4.1 — Khởi động lại Codex:** thoát hẳn Codex desktop (⌘Q) rồi mở lại; với CLI, mở phiên `codex` mới.
Trong CLI, gõ `/mcp` để xem các server đang bật.

---

## 5. Dùng thử

Nói tự nhiên trong chat, tiếng Việt hay tiếng Anh đều được:

| Bạn nói | AI làm |
|---|---|
| "ghi chú lại giúp mình: mai họp 9h, chuẩn bị slide Q1" | `create_note` vào **Inbox** |
| "note vào notebook Coding, tag rust: cách viết MCP server bằng rmcp" | `create_note` với notebook + tag (tag chưa có thì tự tạo) |
| "thêm vào note họp team: đã chốt ngày demo 20/12" | `search_notes` tìm note, rồi `append_to_note` ghi thêm vào cuối |
| "mình có note nào về họp team không?" | `search_notes`, rồi `get_note` để đọc |
| "tạo notebook Học tập/Rust cho mình" | `create_notebook` (notebook nào trên đường dẫn chưa có thì tạo) |
| "đánh dấu note này đang làm" khi tạo | `status: "Active"` / "Đang làm" |
| "sửa note kế hoạch: đổi 'thứ 3' thành 'thứ 4'" | `replace_in_note` thay đúng đoạn chữ đó |
| "chuyển note này sang notebook Work, gắn tag gấp, ghim lên" | `update_note` |
| "xoá note nháp hôm qua" | `delete_note` (vào Thùng rác, `restore_note` lấy lại được) |
| "đổi tên notebook Học tập thành Study" | `rename_notebook` |

Thay đổi **tự hiện trong cửa sổ Notes sau 1–2 giây** (Quick Notes hỏi thư viện mỗi giây xem có ai khác ghi không), không cần
bấm vào cửa sổ hay khởi động lại Cast. Đang gõ dở thì Notes chờ bạn lưu xong rồi mới đọc lại.

Các công cụ:

| Công cụ | Việc |
|---|---|
| `create_note` | Tạo ghi chú: tiêu đề, nội dung Markdown, notebook (đường dẫn như `Work/Projects`, mặc định Inbox), tag, status, ghim |
| `append_to_note` | Ghi thêm vào cuối một ghi chú (theo id) |
| `replace_in_note` | Sửa một đoạn trong nội dung: thay đúng đoạn chữ cũ bằng chữ mới (hoặc xoá nó) |
| `update_note` | Đổi tiêu đề, nội dung, notebook, tag, status, ghim. Thay cả nội dung cần `revision` từ `get_note`: note bị sửa từ lúc đọc thì từ chối, không đè chữ bạn vừa gõ |
| `delete_note`, `restore_note` | Đưa ghi chú vào Thùng rác / lấy ra lại |
| `create_notebook` | Tạo notebook theo đường dẫn (`Work/Projects`); notebook đã có thì giữ nguyên |
| `rename_notebook`, `move_notebook` | Đổi tên notebook / chuyển nó vào notebook khác hoặc ra ngoài cùng |
| `delete_notebook` | Xoá notebook và các notebook bên trong; ghi chú trong đó vào Thùng rác |
| `search_notes` | Tìm theo chữ, lọc theo notebook / tag / status; không có chữ = ghi chú mới sửa gần đây |
| `get_note` | Đọc đầy đủ một ghi chú |
| `list_notebooks`, `list_tags`, `list_statuses` | Xem notebook, tag, status đang có |

---

## 6. Gỡ lỗi

**AI không thấy công cụ `cast`**
- Đã thoát hẳn (⌘Q) và mở lại Claude Desktop / Codex chưa?
- Kiểm tra lại cú pháp JSON/TOML: một dấu phẩy thừa là cả file bị bỏ qua.
- Claude Desktop ghi log của từng server tại `~/Library/Logs/Claude/` (file `mcp-server-cast.log`).

**Chạy thử server bằng tay** — phải in ra hai dòng JSON, dòng sau liệt kê notebook:

```bash
(printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_notebooks","arguments":{}}}'; sleep 2) \
  | /Applications/Cast.app/Contents/MacOS/cast-mcp
```

**"No such file"** — Cast cũ hơn 0.1.15 hoặc cài ở chỗ khác: làm lại bước 1.

**Dùng file cấu hình Cast khác mặc định** — đặt biến `CAST_CONFIG_PATH` cho server, ví dụ trong Claude Desktop:

```json
"cast": {
  "command": "/Applications/Cast.app/Contents/MacOS/cast-mcp",
  "env": { "CAST_CONFIG_PATH": "/đường/dẫn/config.toml" }
}
```

(`claude mcp add` và `codex mcp add` đều có `--env KEY=VALUE`.)

**Notebook sai tên** — AI nhận lại danh sách notebook có thật và tự chọn lại; không có gì được tạo.

---

## 7. Gỡ cài đặt

```bash
claude mcp remove cast -s user        # Claude Code
codex mcp remove cast                 # Codex (hoặc xoá mục [mcp_servers.cast] trong ~/.codex/config.toml)
```

Claude Desktop: xoá mục `"cast"` trong `claude_desktop_config.json` rồi ⌘Q, mở lại.

Gỡ MCP không đụng tới ghi chú: chúng vẫn nằm trong `notes-library.db` cạnh file cấu hình của Cast.
