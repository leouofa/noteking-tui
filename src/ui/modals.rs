use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, DeleteTarget, Modal};
use crate::format::format_bytes;
use crate::input::{InputMode, TextInput};
use crate::ui::theme;

pub fn render(f: &mut Frame, app: &App) {
    let modal = match &app.modal {
        Some(m) => m,
        None => return,
    };

    match modal {
        Modal::HostSwitcher {
            cursor,
            custom_input,
            entering_custom,
        } => render_host_switcher(f, app, *cursor, custom_input, *entering_custom),
        Modal::Search { input } => render_search(f, input),
        Modal::QuickAppendNote {
            content_input,
            section_input,
            as_task,
            focus_field,
        } => render_quick_append(f, content_input, section_input, *as_task, *focus_field),
        Modal::ProjectForm {
            id,
            name_input,
            desc_input,
            focus_desc,
        } => render_project_form(f, id.is_some(), name_input, desc_input, *focus_desc),
        Modal::NoteForm {
            id,
            title_input,
            project_choice_idx,
            pinned,
            focus_field,
        } => render_note_form(
            f,
            app,
            id.is_some(),
            title_input,
            *project_choice_idx,
            *pinned,
            *focus_field,
        ),
        Modal::ConfirmDelete { target } => render_confirm_delete(f, target),
        Modal::Attachments {
            cursor,
            upload_input,
            dest_input,
        } => render_attachments(
            f,
            app,
            *cursor,
            upload_input.as_ref(),
            dest_input.as_ref(),
        ),
        Modal::Help => render_help(f, app.config.allow_host_switcher),
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn modal_block<'a>(title: &'a str, border_color: Color) -> Block<'a> {
    Block::default()
        .title(Span::styled(
            title,
            Style::default()
                .fg(border_color)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(theme::BG_DARK).fg(theme::FG_PRIMARY))
}

fn render_input_line<'a>(
    prefix: Span<'a>,
    input: &'a TextInput,
    placeholder: &'a str,
    focused: bool,
) -> Line<'a> {
    if !focused {
        let text_span = if input.is_empty() {
            Span::styled(placeholder, Style::default().fg(theme::FG_MUTED))
        } else {
            Span::styled(input.as_str(), Style::default().fg(theme::FG_PRIMARY))
        };
        return Line::from(vec![prefix, text_span]);
    }

    let cursor_bg = match (input.mode(), input.pending()) {
        (_, Some(_)) => theme::ORANGE,
        (InputMode::Insert, None) => theme::ACCENT,
        (InputMode::Normal, None) => theme::PURPLE,
    };
    let cursor_style = Style::default()
        .fg(theme::BG_DARK)
        .bg(cursor_bg)
        .add_modifier(Modifier::BOLD);
    let text_style = Style::default()
        .fg(theme::FG_PRIMARY)
        .add_modifier(Modifier::BOLD);

    if input.is_empty() {
        return Line::from(vec![
            prefix,
            Span::styled(" ", cursor_style),
            Span::styled(placeholder, Style::default().fg(theme::FG_MUTED)),
        ]);
    }

    let (before, at_cursor, after) = input.split_at_cursor();
    let mut spans = vec![prefix];
    if !before.is_empty() {
        spans.push(Span::styled(before, text_style));
    }
    match at_cursor {
        Some(ch) => {
            spans.push(Span::styled(ch.to_string(), cursor_style));
            if !after.is_empty() {
                spans.push(Span::styled(after, text_style));
            }
        }
        None => {
            spans.push(Span::styled(" ", cursor_style));
        }
    }
    Line::from(spans)
}

fn render_host_switcher(
    f: &mut Frame,
    app: &App,
    cursor: usize,
    custom_input: &TextInput,
    entering_custom: bool,
) {
    let area = centered_rect(60, 45, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Switch NoteKing Host URL ", theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        format!("Current Active Host: {}", app.config.base_url),
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Preset Hosts:",
        Style::default().fg(theme::FG_SECONDARY),
    )));

    for (i, preset) in app.preset_hosts.iter().enumerate() {
        let is_sel = !entering_custom && cursor == i;
        let prefix = if is_sel { " ▶ " } else { "   " };
        let style = if is_sel {
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else if *preset == app.config.base_url {
            Style::default().fg(theme::GREEN)
        } else {
            Style::default().fg(theme::FG_PRIMARY)
        };
        let active_mark = if *preset == app.config.base_url {
            " (active)"
        } else {
            ""
        };
        lines.push(Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(preset.as_str(), style),
            Span::styled(active_mark, Style::default().fg(theme::GREEN)),
        ]));
    }

    lines.push(Line::from(""));
    let custom_sel = entering_custom || cursor == app.preset_hosts.len();
    let custom_prefix = if custom_sel {
        " ▶ Custom URL: "
    } else {
        "   Custom URL: "
    };
    let custom_style = if custom_sel {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    lines.push(render_input_line(
        Span::styled(custom_prefix, custom_style),
        custom_input,
        "(type URL e.g. http://100.96.219.81:3009)",
        entering_custom,
    ));

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Keys: ↑/↓: select preset | Tab: toggle custom edit | Enter: apply | Esc: normal/cancel",
        Style::default().fg(theme::FG_MUTED),
    )));

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_search(f: &mut Frame, input: &TextInput) {
    let area = centered_rect(50, 20, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Search Notes ", theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let lines = vec![
        Line::from(Span::styled(
            "Filter query (title or body):",
            Style::default().fg(theme::FG_SECONDARY),
        )),
        render_input_line(
            Span::styled(" / ", Style::default().fg(theme::ACCENT)),
            input,
            "(type keyword...)",
            true,
        ),
        Line::from(""),
        Line::from(Span::styled(
            "Enter: apply filter | Esc: normal mode / clear & cancel",
            Style::default().fg(theme::FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_quick_append(
    f: &mut Frame,
    content_input: &TextInput,
    section_input: &TextInput,
    as_task: bool,
    focus_field: usize,
) {
    let area = centered_rect(64, 36, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Quick Append to Note ", theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let content_style = if focus_field == 0 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let sec_style = if focus_field == 1 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let task_style = if focus_field == 2 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let prefix_str = if as_task { " - [ ] " } else { " > " };

    let lines = vec![
        Line::from(Span::styled("Markdown content / log entry:", content_style)),
        render_input_line(
            Span::styled(prefix_str, Style::default().fg(theme::GREEN)),
            content_input,
            "(enter note text or task)",
            focus_field == 0,
        ),
        Line::from(""),
        Line::from(Span::styled("Section header (optional):", sec_style)),
        render_input_line(
            Span::styled(" ## ", Style::default().fg(theme::CYAN)),
            section_input,
            "(leave blank to append to end of note)",
            focus_field == 1,
        ),
        Line::from(""),
        Line::from(Span::styled("Format (Space to toggle):", task_style)),
        Line::from(vec![Span::styled(
            if as_task {
                " [x] Format as checklist task (- [ ] ...)"
            } else {
                " [ ] Standard Markdown paragraph / note entry"
            },
            if as_task {
                Style::default()
                    .fg(theme::GREEN)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_SECONDARY)
            },
        )]),
        Line::from(""),
        Line::from(Span::styled(
            "Tab: switch field | Enter: append to note | Esc: normal/cancel",
            Style::default().fg(theme::FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_project_form(
    f: &mut Frame,
    is_edit: bool,
    name: &TextInput,
    desc: &TextInput,
    focus_desc: bool,
) {
    let area = centered_rect(60, 32, f.area());
    f.render_widget(Clear, area);

    let title_str = if is_edit {
        " Edit Project "
    } else {
        " New Project "
    };
    let block = modal_block(title_str, theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let name_style = if !focus_desc {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let desc_style = if focus_desc {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let lines = vec![
        Line::from(Span::styled("Project Name:", name_style)),
        render_input_line(
            Span::styled(" > ", Style::default().fg(theme::PURPLE)),
            name,
            "(required)",
            !focus_desc,
        ),
        Line::from(""),
        Line::from(Span::styled("Description (optional):", desc_style)),
        render_input_line(
            Span::styled(" > ", Style::default().fg(theme::PURPLE)),
            desc,
            "(optional)",
            focus_desc,
        ),
        Line::from(""),
        Line::from(Span::styled(
            "Tab: switch field | Enter: save | Esc: normal/cancel",
            Style::default().fg(theme::FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_note_form(
    f: &mut Frame,
    app: &App,
    is_edit: bool,
    title_input: &TextInput,
    project_idx: usize,
    pinned: bool,
    focus_field: usize,
) {
    let area = centered_rect(65, 36, f.area());
    f.render_widget(Clear, area);

    let title_str = if is_edit {
        " Edit Note Metadata "
    } else {
        " New Note "
    };
    let block = modal_block(title_str, theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let title_style = if focus_field == 0 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let proj_style = if focus_field == 1 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let pin_style = if focus_field == 2 {
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::FG_PRIMARY)
    };

    let proj_label = if project_idx == 0 {
        "None (Standalone Scratchpad)".to_string()
    } else if let Some(p) = app.projects.get(project_idx - 1) {
        p.name.clone()
    } else {
        "None".to_string()
    };

    let lines = vec![
        Line::from(Span::styled("Title:", title_style)),
        render_input_line(
            Span::styled(" > ", Style::default().fg(theme::ACCENT)),
            title_input,
            "(enter note title)",
            focus_field == 0,
        ),
        Line::from(""),
        Line::from(Span::styled("Project (use ←/→ to change):", proj_style)),
        Line::from(vec![
            Span::styled(" [◄ ", Style::default().fg(theme::PURPLE)),
            Span::styled(proj_label, proj_style),
            Span::styled(" ►]", Style::default().fg(theme::PURPLE)),
        ]),
        Line::from(""),
        Line::from(Span::styled("Pin status (Space to toggle):", pin_style)),
        Line::from(vec![Span::styled(
            if pinned {
                " [x] ★ Pinned"
            } else {
                " [ ] Unpinned"
            },
            if pinned {
                Style::default()
                    .fg(theme::YELLOW)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_SECONDARY)
            },
        )]),
        Line::from(""),
        Line::from(Span::styled(
            "Tab: switch field | Enter: save | Esc: normal/cancel",
            Style::default().fg(theme::FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_confirm_delete(f: &mut Frame, target: &DeleteTarget) {
    let area = centered_rect(50, 22, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Confirm Deletion ", theme::RED);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let desc = match target {
        DeleteTarget::Project(p) => format!(
            "Project: \"{}\" (notes preserved as standalone)",
            p.name
        ),
        DeleteTarget::Note(n) => format!("Note: \"{}\"", n.title),
        DeleteTarget::Attachment { filename, .. } => format!("Attachment: \"{}\"", filename),
    };

    let lines = vec![
        Line::from(Span::styled(
            "Are you sure you want to permanently delete this?",
            Style::default()
                .fg(theme::RED)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(desc, Style::default().fg(theme::FG_PRIMARY))),
        Line::from(""),
        Line::from(Span::styled(
            "y / Enter: delete | n / Esc: cancel",
            Style::default().fg(theme::FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines), inner);
}

fn render_attachments(
    f: &mut Frame,
    app: &App,
    cursor: usize,
    upload_input: Option<&TextInput>,
    dest_input: Option<&TextInput>,
) {
    let area = centered_rect(70, 50, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Note Context Attachments ", theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(upload_path) = upload_input {
        let lines = vec![
            Line::from(Span::styled(
                "Upload File to Current Note:",
                Style::default()
                    .fg(theme::ACCENT)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            render_input_line(
                Span::styled("Path: ", Style::default().fg(theme::FG_PRIMARY)),
                upload_path,
                "(type absolute or relative file path...)",
                true,
            ),
            Line::from(""),
            Line::from(Span::styled(
                "Enter: upload | Esc: normal/cancel",
                Style::default().fg(theme::FG_MUTED),
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
        return;
    }

    if let Some(dest_path) = dest_input {
        let lines = vec![
            Line::from(Span::styled(
                "Save Attachment to Disk:",
                Style::default()
                    .fg(theme::GREEN)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            render_input_line(
                Span::styled("Destination: ", Style::default().fg(theme::FG_PRIMARY)),
                dest_path,
                "(enter destination path...)",
                true,
            ),
            Line::from(""),
            Line::from(Span::styled(
                "Enter: download | Esc: normal/cancel",
                Style::default().fg(theme::FG_MUTED),
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
        return;
    }

    let attachments = app
        .current_note
        .as_ref()
        .map(|d| d.attachments.clone())
        .unwrap_or_default();

    let mut items = Vec::new();

    if attachments.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "  (no attachments on this note — press 'u' to upload a file)",
            Style::default().fg(theme::FG_MUTED),
        ))));
    } else {
        for (i, att) in attachments.iter().enumerate() {
            let is_sel = cursor == i;
            let prefix = if is_sel { " ▶ " } else { "   " };
            let style = if is_sel {
                Style::default()
                    .fg(theme::ACCENT)
                    .bg(theme::BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_PRIMARY)
            };

            let size_str = format_bytes(att.byte_size);
            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("{:<30} ", att.filename), style),
                Span::styled(
                    format!("{:>10} ", size_str),
                    Style::default().fg(theme::CYAN),
                ),
                Span::styled(
                    att.content_type.as_deref().unwrap_or("unknown"),
                    Style::default().fg(theme::FG_MUTED),
                ),
            ]);
            items.push(ListItem::new(line));
        }
    }

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)])
        .split(inner);

    f.render_widget(List::new(items), layout[0]);

    let footer = Paragraph::new(Line::from(Span::styled(
        "Keys: j/k: select | u: upload file | s: save to disk | y: copy URL | d: delete | Esc: close",
        Style::default().fg(theme::FG_MUTED),
    )));
    f.render_widget(footer, layout[1]);
}

fn render_help(f: &mut Frame, allow_switch: bool) {
    let area = centered_rect(76, 82, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" NoteKing-TUI Keyboard Shortcuts & Help ", theme::ACCENT);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let host_line = if allow_switch {
        Line::from("  H / u          Switch Host URL presets or enter custom URL")
    } else {
        Line::from(
            "  H / u          [Locked by NOTEKING_REMOTE_URL] (pass --allow-switch to enable)",
        )
    };

    let lines = vec![
        Line::from(Span::styled(
            "Navigation & Focus",
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  1, 2, 3        Direct focus to pane 1 (Sidebar), 2 (Notes), 3 (Detail)"),
        Line::from("  Tab / BackTab  Cycle focus forward / backward between panes"),
        Line::from("  h / l          Move focus left / right"),
        Line::from("  j / k          Move selection down / up in focused pane"),
        Line::from("  Enter          Enter pane 2 from sidebar, or pane 3 from notes list"),
        Line::from(""),
        Line::from(Span::styled(
            "Note Detail, Markdown & Checklists (Pane 3)",
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  v / m          Toggle between Styled Preview and Raw Markdown (line numbers)"),
        Line::from("  j / k          Scroll note (or navigate checklist items when present)"),
        Line::from("  Space / Enter  Toggle active checklist item [ ] ⇄ [x] (if note has tasks)"),
        Line::from("  a              Quick-append Markdown section, log entry, or task to note"),
        Line::from("  E              Open note Markdown body in external $EDITOR (nvim/vim/nano)"),
        Line::from("  J / K          Scroll detail document view down / up by 3 lines"),
        Line::from("  g / G          Jump to top / bottom of note document"),
        Line::from("  c / Y          Copy entire Markdown body to system clipboard"),
        Line::from("  y              Yank active task text (or note title) to system clipboard"),
        Line::from(""),
        Line::from(Span::styled(
            "Workspace Management & Modals",
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )),
        host_line,
        Line::from("  /              Search & filter notes by title or body in real-time"),
        Line::from("  n              Create New Project (in pane 1) or Note (in pane 2/3)"),
        Line::from("  e              Edit metadata of selected Project or Note"),
        Line::from("  d              Delete selected Project, Note, or Attachment"),
        Line::from("  p              Toggle pinned status of selected Note"),
        Line::from("  K / J          Reorder pinned notes up / down (in Pinned scope)"),
        Line::from("  A              Open attachments manager modal (upload, download, delete)"),
        Line::from("  r              Refresh all data from NoteKing server"),
        Line::from("  ?              Open this help dialog"),
        Line::from("  q              Quit application (or Esc to close dialogs)"),
        Line::from(""),
        Line::from(Span::styled(
            "Modal Vim Editing (Text Fields)",
            Style::default()
                .fg(theme::PURPLE)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  Esc            Insert → Normal mode (or close modal when in Normal mode)"),
        Line::from("  i / a / I / A  Insert before, append after, start of line, end of line"),
        Line::from("  h / l / w / b  Move left, right, next word, previous word (Normal)"),
        Line::from("  0 / $ / ← / →  Start/end of line or char navigation"),
        Line::from("  x / r<c> / D   Delete char, replace char, delete to end of line"),
        Line::from("  dd/dw/db/d$/d0 Delete line, word forward, word backward, to end, to start"),
    ];

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}
