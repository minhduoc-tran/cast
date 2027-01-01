# Task Manager

Projects, tasks and subtasks as a Kanban board, a list and a Gantt chart. A native SwiftUI/AppKit app for Apple Silicon and macOS 13 or later: no web view, no server, no packages. It takes its language and its light or dark theme from Cast.

## Working with tasks

Search Cast for **Task Manager**, **New Task**, **Tasks Due Today**, **New Task Project** or a view's name.

- **Kanban**: drag tasks between the columns, or up and down in one. Subtasks are counted on their parent, and get a row of their own only where the parent is not shown (as in Today).
- **Columns** are yours: + after the last one adds another. Double-click a name to change it, drag it to move the column, and use its ⋯ menu for the color, whether it counts as done, and deleting (its tasks go to the column you pick). All projects share them, and ⌘Z takes any of it back.
- **List**: tasks by status with their subtasks under them.
- **Gantt**: drag a bar to move it, an edge to change one end, and across an empty row to plan a task. Pull the dot after a bar to the task that waits for it. Scroll as far as you like; pinch to zoom. A parent without dates spans those of its subtasks. Arrows inform: they do not move or block anything.
- A click opens a task on the right, where everything is changed in place and saved as you go. ⌘ or ⇧ click picks several, to change at once.
- Drag tasks onto a project or the Archive in the sidebar. Files can be dropped on an open task: a copy is kept.
- Moving or archiving a task takes its subtasks along. Archived items can be restored; only the app, after asking, deletes for good.

| Key | Action |
| --- | --- |
| ⌘N / ⇧⌘N | New task / new project |
| ⌘1 ⌘2 ⌘3 | Kanban, List, Gantt |
| ↑ ↓ ← → | Go between tasks; in List and Gantt ← → fold and unfold |
| Space | Mark as done, or not |
| Return | Edit the name |
| ⌥⌘1 to ⌥⌘9 | Put in the first to ninth column |
| ⌘D / ⌘⌫ | Duplicate / archive |
| ⌘Z / ⇧⌘Z | Undo / redo |
| ⌘F | Find in what is shown |
| ⇧⌘T / ⌘T | Tasks due today / today in Gantt |
| ⇧⌘L | Show or hide the sidebar |
| Esc | Close the task, or leave a field |

## Using MCP

**Connect an AI (MCP)** in the sidebar gives client commands and JSON for the actual installation path. For the standard per-user installation, choose one command and restart the client.

```sh
codex mcp add cast-tasks -- "$HOME/Applications/Cast Plugins/Task Manager.app/Contents/MacOS/TaskManager" --mcp
claude mcp add cast-tasks -s user -- "$HOME/Applications/Cast Plugins/Task Manager.app/Contents/MacOS/TaskManager" --mcp
```

The standalone stdio process works when the GUI is closed. It uses the same local workspace and does not need the Cast Notes server. Only connect clients you trust with access to all projects, tasks, comments, attachment names and sizes. MCP cannot open arbitrary paths, attach files, read attachment contents or permanently delete items.

| Tools | Usage |
| --- | --- |
| list_projects, create_project, update_project | Discover UUIDs or create and move projects using parent IDs |
| list_statuses | The columns, in order: IDs, names and which count as done |
| list_tasks, get_task | Search by project, query, parent, tag, dueBy, status, priority or assignee. Use offset and limit for paging |
| create_task, update_task | Set project and title. Pass a parent task UUID for subtasks. Use YYYY-MM-DD dates and an array of task UUIDs for dependencies |
| add_comment | Append text to a task |
| archive_task, restore_task, archive_project, restore_project | Archive or restore a branch |

Use the current version from get_task or list_projects when updating. Stale versioned edits fail without overwriting newer work. Omitting version applies the supplied fields to the latest record. A status is given by its ID or its name; list_statuses has them, as the user can change them. New tasks start in the first open one. Priorities are low, normal, high and urgent.

## Data and development

Data lives in `~/Library/Application Support/io.github.minhduoc-tran.cast.task-manager/`: `workspace.json` and the copies in `Files`. Back up the folder while the app and its MCP processes are closed. Dev builds have a folder of their own.

`Model`, `Stages`, `Store` and `Tools` are the data, its file and the MCP server; `Session` runs the window's actions on them in transactions; `TasksModel` is what the window shows; `GanttCanvas` draws the chart.

```sh
./cast plugin check task-manager
plugins/task-manager/test.sh
./cast plugin dev task-manager
```

The tests use throwaway data: the model, files, undo, dragging, the Gantt view, 2000 tasks, and several MCP clients writing at once.
