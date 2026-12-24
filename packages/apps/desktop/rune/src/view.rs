//! The screen: toolbar, editable grid, status bar.

use std::borrow::Cow;

use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, EditableGrid, GridColumn, Kit};

use crate::sheet;
use crate::state::State;

fn tool(label: &'static str, on_press: impl Fn(&mut State) + 'static, k: &Kit) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(on_press)
        .build(k)
}

fn tool_labeled(label: String, on_press: impl Fn(&mut State) + 'static, k: &Kit) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(on_press)
        .build(k)
}

fn separator(k: &Kit) -> El {
    rune::el().w(1.0).h(16.0).fill(k.c.border_muted)
}

fn toolbar(s: &State, k: &Kit) -> El {
    let title = s.title();
    let delim_label = match s.delimiter {
        b'\t' => "Delim: tab".to_string(),
        d => format!("Delim: {}", d as char),
    };
    let header_label = if s.header {
        "Header: on".to_string()
    } else {
        "Header: off".to_string()
    };
    row()
        .w_full()
        .items_center()
        .gap(4.0)
        .child(
            text("OpenCSV")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(text(title).font(k.ty.text_small).color(k.c.text_muted))
        .child(rune::el().grow(1.0))
        .child(tool("New", |s| s.new_sheet(), k))
        .child(tool("Open…", |s| s.open_prompting(), k))
        .child(tool("Save", |s| s.save_prompting(), k))
        .child(tool_labeled(delim_label, |s| s.cycle_delimiter(), k))
        .child(tool_labeled(header_label, |s| s.toggle_header(), k))
        .child(separator(k))
        .child(tool("+ Row", |s| s.add_row(), k))
        .child(tool("− Row", |s| s.delete_selected_rows(), k))
        .child(tool("+ Col", |s| s.add_column(), k))
        .child(tool("− Col", |s| s.delete_selected_columns(), k))
        .child(separator(k))
        .child(
            Button::new("Undo")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .disabled(s.sheet.undo.is_empty())
                .on_press(|s: &mut State| s.undo())
                .build(k),
        )
        .child(
            Button::new("Redo")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .disabled(s.sheet.redo.is_empty())
                .on_press(|s: &mut State| s.redo())
                .build(k),
        )
        .child(separator(k))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme-toggle"),
        )
}

fn grid(s: &State, k: &Kit) -> El {
    let width = s.sheet.width().max(1);
    let columns: Vec<GridColumn> = (0..width)
        .map(|c| {
            GridColumn::new(format!("c{c}"), sheet::column_title(&s.sheet, c, s.header))
                .flex(1.0)
                .min(90.0)
        })
        .collect();
    EditableGrid::new(
        |s: &State| &s.grid,
        |s: &mut State| &mut s.grid,
        |s: &State| s.sheet.row_count(),
        |_: &State, i| Cow::Owned(format!("r{i}")),
    )
    .name("Sheet")
    .columns(columns)
    .cell_text(|s: &State, row, col_id| {
        let col = col_id
            .strip_prefix('c')
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(0);
        s.sheet.cell(row, col).to_string()
    })
    .on_commit_batch(|s: &mut State, edits, kind, _tx| s.commit(edits, kind))
    .zebra(true)
    .page_rows(25)
    .version(s.version)
    .build(s, k)
    .grow(1.0)
    .min_h(0.0)
}

fn status_bar(s: &State, k: &Kit) -> El {
    let summary = s.summary();
    let notice = s.notice.as_ref().map(|n| n.text.clone());
    let notice_color = if s.notice.as_ref().is_some_and(|n| n.is_error) {
        k.c.danger.fg
    } else {
        k.c.text_muted
    };
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(text(summary).font(k.ty.text_small).color(k.c.text_muted))
        .child(rune::el().grow(1.0))
        .child(
            text(notice.unwrap_or_default())
                .font(k.ty.text_small)
                .color(notice_color),
        )
}

/// The whole window: toolbar, grid, status bar.
pub fn view(s: &State, k: &Kit) -> El {
    col().w_full().h_full().fill(k.c.page).child(
        col()
            .key("frame")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(8.0)
            .gap(6.0)
            // Clears the macOS traffic lights; harmless on other platforms.
            .child(rune::el().h(14.0))
            .child(toolbar(s, k))
            .child(
                rune::el()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .radius(k.radius.md)
                    .fill(k.c.bg_base)
                    .clip_rounded(k.radius.md)
                    .child(grid(s, k)),
            )
            .child(status_bar(s, k)),
    )
}
