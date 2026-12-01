use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::app::{App, Pane};
use crate::ui::theme;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Sidebar;
    let title_style = theme::pane_title_style(is_focused);

    let mut items = Vec::new();

    // Virtual Scopes
    let scopes = [
        ("All Notes", app.stats.total_notes),
        ("★ Pinned", app.stats.pinned_notes),
        ("Standalone", app.stats.standalone_notes),
    ];

    for (i, (label, count)) in scopes.iter().enumerate() {
        let is_selected = app.sidebar_selected == i;
        let prefix = if is_selected { "▶ " } else { "  " };

        let style = if is_selected {
            Style::default()
                .fg(theme::ACCENT)
                .bg(theme::BG_HIGHLIGHT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme::FG_PRIMARY)
        };

        let count_str = format!("({})", count);
        let line = Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(format!("{:<14}", label), style),
            Span::styled(count_str, Style::default().fg(theme::FG_MUTED)),
        ]);
        items.push(ListItem::new(line));
    }

    // Divider
    items.push(ListItem::new(Line::from(Span::styled(
        " ───────────────────────",
        Style::default().fg(theme::FG_MUTED),
    ))));

    // Projects Header
    items.push(ListItem::new(Line::from(Span::styled(
        "  PROJECTS",
        Style::default()
            .fg(theme::FG_MUTED)
            .add_modifier(Modifier::BOLD),
    ))));

    if app.projects.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   (no projects)",
            Style::default().fg(theme::FG_MUTED),
        ))));
    } else {
        for (idx, proj) in app.projects.iter().enumerate() {
            let actual_idx = idx + 3;
            let is_selected = app.sidebar_selected == actual_idx;
            let prefix = if is_selected { "▶ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .fg(theme::ACCENT)
                    .bg(theme::BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_PRIMARY)
            };

            let count_str = format!("({})", proj.notes_count);
            let name_truncated = if proj.name.chars().count() > 14 {
                let s: String = proj.name.chars().take(13).collect();
                format!("{}…", s)
            } else {
                proj.name.clone()
            };

            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("{:<14}", name_truncated), style),
                Span::styled(count_str, Style::default().fg(theme::FG_MUTED)),
            ]);
            items.push(ListItem::new(line));
        }
    }

    // Divider
    items.push(ListItem::new(Line::from(Span::styled(
        " ───────────────────────",
        Style::default().fg(theme::FG_MUTED),
    ))));

    // Pinned Header
    items.push(ListItem::new(Line::from(Span::styled(
        "  PINNED",
        Style::default()
            .fg(theme::FG_MUTED)
            .add_modifier(Modifier::BOLD),
    ))));

    if app.pinned_notes.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   (no pinned notes)",
            Style::default().fg(theme::FG_MUTED),
        ))));
    } else {
        for (idx, note) in app.pinned_notes.iter().enumerate() {
            let actual_idx = 3 + app.projects.len() + idx;
            let is_selected = app.sidebar_selected == actual_idx;
            let prefix = if is_selected { "▶ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .fg(theme::ACCENT)
                    .bg(theme::BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::FG_PRIMARY)
            };

            let char_count = note.title.chars().count();
            let name_truncated = if char_count > 22 {
                let s: String = note.title.chars().take(21).collect();
                format!("{}…", s)
            } else {
                note.title.clone()
            };

            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(name_truncated, style),
            ]);
            items.push(ListItem::new(line));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(theme::pane_border_type(is_focused))
        .border_style(theme::pane_border_style(is_focused))
        .style(Style::default().bg(theme::BG_DARK).fg(theme::FG_PRIMARY))
        .title(Span::styled(" [1] Scopes & Projects ", title_style));

    let list = List::new(items)
        .style(Style::default().bg(theme::BG_DARK).fg(theme::FG_PRIMARY))
        .block(block);
    f.render_widget(list, area);
}
