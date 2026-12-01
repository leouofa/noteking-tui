use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::app::{App, Pane, ScopeItem};
use crate::checklist::checklist_progress;
use crate::format::date_short;
use crate::ui::theme;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Notes;
    let title_style = theme::pane_title_style(is_focused);

    let scope_name = match app.get_sidebar_item(app.sidebar_selected) {
        ScopeItem::All => "All Notes".to_string(),
        ScopeItem::Pinned => "★ Pinned".to_string(),
        ScopeItem::Standalone => "Standalone".to_string(),
        ScopeItem::Project(p) => p.name,
        ScopeItem::PinnedNote(n) => format!("★ {}", n.title),
    };

    let title_text = format!(" [2] Notes ({} · {}) ", scope_name, app.notes.len());

    let mut items = Vec::new();

    if app.notes.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "  (no notes found — press 'n' to create one)",
            Style::default().fg(theme::FG_MUTED),
        ))));
    } else {
        for (idx, note) in app.notes.iter().enumerate() {
            let is_selected = app.notes_selected == idx;
            let cursor = if is_selected { "▶ " } else { "  " };

            let star = if note.pinned { "★ " } else { "  " };
            let star_style = if note.pinned {
                Style::default().fg(theme::YELLOW)
            } else {
                Style::default().fg(theme::FG_MUTED)
            };

            let item_title_style = if is_selected {
                Style::default()
                    .fg(theme::ACCENT)
                    .bg(theme::BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_PRIMARY)
            };

            // Checklist progress if note contains tasks
            let (done, total) = checklist_progress(note.body.as_deref().unwrap_or(""));
            let progress_span = if total > 0 {
                let color = if done == total {
                    theme::GREEN
                } else if done > 0 {
                    theme::YELLOW
                } else {
                    theme::FG_MUTED
                };
                Span::styled(format!(" [{}/{}]", done, total), Style::default().fg(color))
            } else {
                Span::raw("")
            };

            // Attachments indicator
            let att_span = if note.attachments_count > 0 {
                Span::styled(
                    format!(" 📎{}", note.attachments_count),
                    Style::default().fg(theme::ACCENT),
                )
            } else {
                Span::raw("")
            };

            // Project badge
            let proj_span = if let Some(pname) = &note.project_name {
                Span::styled(
                    format!(" · {}", pname),
                    Style::default().fg(theme::PURPLE),
                )
            } else {
                Span::raw("")
            };

            let date_str = note
                .updated_at
                .as_deref()
                .map(date_short)
                .unwrap_or_default();
            let date_span = Span::styled(
                format!("  {}", date_str),
                Style::default().fg(theme::FG_MUTED),
            );

            let line = Line::from(vec![
                Span::styled(cursor, item_title_style),
                Span::styled(star, star_style),
                Span::styled(note.title.clone(), item_title_style),
                progress_span,
                att_span,
                proj_span,
                date_span,
            ]);

            items.push(ListItem::new(line));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme::pane_border_type(is_focused))
        .border_style(theme::pane_border_style(is_focused))
        .style(Style::default().bg(theme::BG_MAIN).fg(theme::FG_PRIMARY))
        .title(Span::styled(title_text, title_style));

    let list = List::new(items)
        .style(Style::default().bg(theme::BG_MAIN).fg(theme::FG_PRIMARY))
        .block(block);
    f.render_widget(list, area);
}
