//! Arrange the schedule editor and its controls.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot};

// Tenko's own Schedule, arranged by the `editor-view` setting (editor `list`).
// Tenko sends only that choice, draws every row and runs every command.
// - tools: Filters, More and New Task as `filters`, `more` and `add`. List all
//   three in any order, or none for Tenko's order.
// - parts: `compact` and `details` (both required) and `calendar` are the view
//   switch, in segment order. The first of Compact and Detailed is the view a
//   new layout opens in. `items` (required) holds the rows, and its tools order
//   each row's menu: `edit`, `move` and `remove` are required, `skip` (Skip
//   This One) is optional. `add-section` shows the Add Section row. An
//   optional part or tool left out is not shown.
// - columns: up to eight Detailed columns, each with a header of at most 36
//   characters: added, started, due, edited, completed, priority, status,
//   tags, type, description, blockers, subtasks, done-subtasks or age. A
//   Detailed card already shows its status, priority, blockers, subtask
//   progress and tags with their own editors: a column for one of them shows
//   it twice.
// Keep `compact: false`: this editor has no compact density (Compact rows are
// the `compact` part). Tenko keeps its own Schedule for a table it cannot
// read. Keep `standard` first: it reproduces Tenko's layout.
const STANDARD: EditorView = EditorView {
    compact: false,
    tools: &[Slot("filters", "", ""), Slot("more", "", ""), Slot("add", "", "")],
    columns: &[("added", "Date added"), ("started", "Date started"), ("due", "Due date")],
    parts: &[
        Part::of("compact", Kind::Summary),
        Part::of("details", Kind::Summary),
        Part::of("calendar", Kind::Summary),
        Part { tools: &[Slot("edit", "", ""), Slot("skip", "", ""), Slot("move", "", ""), Slot("remove", "", "")],
            ..Part::of("items", Kind::Records) },
        Part::of("add-section", Kind::Summary),
    ],
};

// Planning: Detailed first, each card with its priority and tags and the due
// date as the one column, Move to Section first in each row's menu, and no
// Calendar view. A Schedule that already has its own view and columns keeps
// them until the layout changes.
const PLANNING: EditorView = EditorView {
    compact: false,
    tools: &[Slot("filters", "", ""), Slot("more", "", ""), Slot("add", "", "")],
    columns: &[("due", "Due date")],
    parts: &[
        Part::of("details", Kind::Summary),
        Part::of("compact", Kind::Summary),
        Part { tools: &[Slot("move", "", ""), Slot("edit", "", ""), Slot("skip", "", ""), Slot("remove", "", "")],
            ..Part::of("items", Kind::Records) },
        Part::of("add-section", Kind::Summary),
    ],
};

/// The Schedule's arrangement for one `editor-view` choice. An unknown choice
/// keeps Tenko's layout, and an editor this package does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("list", "planning") => Some(&PLANNING),
        ("list", _) => Some(&STANDARD),
        _ => None,
    }
}

export_workspace!(view = editor_view);
