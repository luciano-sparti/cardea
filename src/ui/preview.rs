use crate::app::{App, Focus};
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_preview(f: &mut Frame, app: &mut App, area: Rect, theme: &Theme) {
    let is_focused = app.focus == Focus::Preview;
    app.preview_rect = area;

    let inner_width = area.width.saturating_sub(2);
    let inner_height = area.height.saturating_sub(2);

    if inner_height == 0 || inner_width == 0 {
        let block = Block::default()
            .title(" 󰋽 Preview ")
            .borders(Borders::ALL)
            .border_style(theme.style_border(is_focused))
            .style(Style::default().bg(theme.bg));
        f.render_widget(block, area);
        return;
    }

    let selected_entry = app.selected_entry().cloned();

    let entry = match selected_entry {
        Some(e) => e,
        None => {
            app.preview_total_lines = 0;
            app.preview_visible_lines = 0;
            let block = Block::default()
                .title(" 󰋽 Preview ")
                .borders(Borders::ALL)
                .border_style(theme.style_border(is_focused))
                .style(Style::default().bg(theme.bg));
            let inner_area = block.inner(area);
            f.render_widget(block, area);
            let p = Paragraph::new("\n  No item selected").style(
                Style::default()
                    .fg(theme.status_fg)
                    .add_modifier(Modifier::ITALIC),
            );
            f.render_widget(p, inner_area);
            return;
        }
    };

    let mut header_lines = Vec::new();

    // Metadata header
    header_lines.push(Line::from(vec![
        Span::styled(
            format!(" {} ", crate::icons::file_icon(&entry, app.icon_style)),
            Style::default().fg(theme.accent),
        ),
        Span::styled(
            entry.name.to_string(),
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        ),
    ]));

    header_lines.push(Line::from(vec![
        Span::styled(" Type: ", Style::default().fg(theme.status_fg)),
        Span::styled(format!("{:?}", entry.kind), Style::default().fg(theme.fg)),
    ]));

    let size_display = if entry.is_dir {
        app.dir_sizes
            .get(&entry.path)
            .map(|&bytes| crate::fs::format_size(bytes))
            .unwrap_or_else(|| entry.formatted_size())
    } else {
        entry.formatted_size()
    };
    header_lines.push(Line::from(vec![
        Span::styled(" Size: ", Style::default().fg(theme.status_fg)),
        Span::styled(size_display, Style::default().fg(theme.fg)),
    ]));

    header_lines.push(Line::from(vec![
        Span::styled(" Modified: ", Style::default().fg(theme.status_fg)),
        Span::styled(entry.formatted_modified(), Style::default().fg(theme.fg)),
    ]));

    header_lines.push(Line::from(vec![
        Span::styled(" Perms: ", Style::default().fg(theme.status_fg)),
        Span::styled(
            entry.formatted_permissions(),
            Style::default().fg(theme.status_fg),
        ),
    ]));

    // Metadata inspector extras (computed off-thread with the preview)
    if let Some(mime) = &app.preview_mime {
        header_lines.push(Line::from(vec![
            Span::styled(" MIME: ", Style::default().fg(theme.status_fg)),
            Span::styled(mime.clone(), Style::default().fg(theme.fg)),
        ]));
    }
    if let Some(sha) = &app.preview_sha256 {
        // Full digests wrap badly in a narrow panel; show a recognizable prefix
        let shown: String = sha.chars().take(16).collect();
        header_lines.push(Line::from(vec![
            Span::styled(" SHA256: ", Style::default().fg(theme.status_fg)),
            Span::styled(format!("{}…", shown), Style::default().fg(theme.fg)),
        ]));
    }

    if let Some(ref target) = entry.symlink_target {
        header_lines.push(Line::from(vec![
            Span::styled(" Target: ", Style::default().fg(theme.status_fg)),
            Span::styled(
                target.to_string_lossy().to_string(),
                Style::default().fg(theme.file_symlink),
            ),
        ]));
    }

    header_lines.push(Line::from(vec![Span::styled(
        " ───────────────────────",
        Style::default().fg(theme.border),
    )]));

    let header_len = header_lines.len();
    let content_height = (inner_height as usize).saturating_sub(header_len);

    // Content area (loaded asynchronously via AsyncScanner::load_preview or load_git_diff).
    // Image files reserve the space below the metadata header for the
    // graphics-protocol render; everything else streams scrollable text lines.
    let mut image_slot: Option<Rect> = None;
    let mut content_lines: Vec<Line<'static>> = Vec::new();
    let mut is_scrollable_content = false;

    if app.preview_is_diff
        && app.preview_loaded_path.as_ref() == Some(&entry.path)
        && matches!(&app.preview_text, Some(Some(_)))
    {
        if let Some(Some(diff_text)) = &app.preview_text {
            is_scrollable_content = true;
            content_lines = render_diff_lines(diff_text, theme);
        }
    } else if entry.is_dir {
        content_lines.push(Line::from(vec![Span::styled(
            "  [Directory - Press Enter to browse]",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::ITALIC),
        )]));
        if !app.dir_sizes.contains_key(&entry.path) {
            content_lines.push(Line::from(vec![Span::styled(
                "  [Press Alt+S to calculate size]",
                Style::default()
                    .fg(theme.status_fg)
                    .add_modifier(Modifier::ITALIC),
            )]));
        }
    } else if app.preview_loaded_path.as_ref() == Some(&entry.path)
        && app.preview_image_protocol.is_some()
    {
        // Dimensions hint first, so the reserved slot starts BELOW it
        let (img_w, img_h) = app.preview_image_dims.unwrap_or((0, 0));
        header_lines.push(Line::from(vec![Span::styled(
            format!("  [{img_w}\u{d7}{img_h} image]"),
            Style::default()
                .fg(theme.status_fg)
                .add_modifier(Modifier::ITALIC),
        )]));
        let meta_lines = header_lines.len() as u16;
        let avail = Rect {
            x: area.x + 1,
            y: area.y + 1 + meta_lines,
            width: inner_width,
            height: inner_height.saturating_sub(meta_lines),
        };
        image_slot = Some(app.centered_image_rect(avail));
    } else if app.preview_loaded_path.as_ref() == Some(&entry.path) {
        match &app.preview_text {
            Some(Some(text)) => {
                is_scrollable_content = true;

                // Markdown files get a custom formatted renderer that
                // understands headers, bold, italic, code blocks, lists, etc.
                let is_markdown = entry
                    .extension
                    .as_deref()
                    .map(|e| matches!(e.to_lowercase().as_str(), "md" | "markdown" | "mdown"))
                    .unwrap_or(false);

                if is_markdown {
                    content_lines = crate::ui::markdown::render_markdown(text, theme);
                } else if let Some(styled) = &app.preview_styled {
                    // Syntax-highlighted rendering when a syntect definition
                    // matched; line numbers keep the theme's own styling
                    for (i, line) in styled.iter().enumerate() {
                        let mut spans = vec![Span::styled(
                            format!("{:3} ", i + 1),
                            Style::default().fg(theme.border),
                        )];
                        spans.extend(line.spans.iter().cloned());
                        content_lines.push(Line::from(spans));
                    }
                } else {
                    for (i, line) in text.lines().enumerate() {
                        content_lines.push(Line::from(vec![
                            Span::styled(
                                format!("{:3} ", i + 1),
                                Style::default().fg(theme.border),
                            ),
                            Span::styled(line.to_string(), Style::default().fg(theme.fg)),
                        ]));
                    }
                }
            }
            Some(None) => {
                // Binary content: xxd-style hex dump (no line numbers)
                if let Some(dump) = &app.preview_hex {
                    is_scrollable_content = true;
                    for (i, line) in dump.lines().enumerate() {
                        let style = if i < 2 {
                            Style::default()
                                .fg(theme.accent)
                                .add_modifier(Modifier::ITALIC)
                        } else {
                            Style::default().fg(theme.fg)
                        };
                        content_lines.push(Line::from(Span::styled(line.to_string(), style)));
                    }
                } else {
                    content_lines.push(Line::from(vec![Span::styled(
                        "  [Binary or unreadable file]",
                        Style::default()
                            .fg(theme.status_fg)
                            .add_modifier(Modifier::ITALIC),
                    )]));
                }
            }
            None => {}
        }
    } else if app.preview_pending_path.as_ref() == Some(&entry.path) {
        content_lines.push(Line::from(vec![Span::styled(
            "  Loading preview…",
            Style::default()
                .fg(theme.status_fg)
                .add_modifier(Modifier::ITALIC),
        )]));
    }

    let total_content = content_lines.len();
    let title = if is_scrollable_content && total_content > 0 {
        let visible = content_height.max(1);
        app.preview_total_lines = total_content;
        app.preview_visible_lines = visible;
        let max_scroll = total_content.saturating_sub(visible);
        if app.preview_scroll > max_scroll {
            app.preview_scroll = max_scroll;
        }
        let base = if app.preview_is_diff {
            "󰊢 Git Diff"
        } else {
            "󰋽 Preview"
        };
        if total_content > visible {
            let start = app.preview_scroll + 1;
            let end = (app.preview_scroll + visible).min(total_content);
            format!(" {} ({}–{}/{}) ", base, start, end, total_content)
        } else {
            format!(" {} ", base)
        }
    } else {
        app.preview_total_lines = 0;
        app.preview_visible_lines = content_height;
        app.preview_scroll = 0;
        if app.preview_is_diff {
            " 󰊢 Git Diff ".to_string()
        } else {
            " 󰋽 Preview ".to_string()
        }
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(theme.style_border(is_focused))
        .style(Style::default().bg(theme.bg));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let mut lines = header_lines;
    if is_scrollable_content && content_height > 0 {
        let has_more_below = app.preview_scroll + content_height < total_content;
        let take_count = if has_more_below && content_height > 1 {
            content_height - 1
        } else {
            content_height
        };
        lines.extend(
            content_lines
                .into_iter()
                .skip(app.preview_scroll)
                .take(take_count),
        );
        if has_more_below && content_height > 1 {
            let remaining = total_content.saturating_sub(app.preview_scroll + take_count);
            lines.push(Line::from(vec![Span::styled(
                format!("  … {} more lines (j/k to scroll)", remaining),
                Style::default()
                    .fg(theme.status_fg)
                    .add_modifier(Modifier::ITALIC),
            )]));
        }
    } else {
        lines.extend(content_lines);
    }

    let paragraph = Paragraph::new(lines).style(Style::default().bg(theme.bg));
    f.render_widget(paragraph, inner_area);

    // Draw the image last so protocol rendering can't overwrite metadata.
    // Resize::Scale upscales to fill the slot; since centered_image_rect
    // already matches the image aspect, this stays undistorted.
    if let Some(slot) = image_slot {
        if slot.width > 0 && slot.height > 0 {
            if let Some(protocol) = app.preview_image_protocol.as_mut() {
                let image_widget = ratatui_image::StatefulImage::default().resize(
                    ratatui_image::Resize::Scale(Some(ratatui_image::FilterType::Triangle)),
                );
                f.render_stateful_widget(image_widget, slot, protocol);
            }
        }
    }
}

/// Colors unified `git diff` output line-by-line for the preview panel.
fn render_diff_lines(diff: &str, theme: &Theme) -> Vec<Line<'static>> {
    diff.lines()
        .map(|line| {
            let style = if line.starts_with("diff --git")
                || line.starts_with("index ")
                || line.starts_with("+++")
                || line.starts_with("---")
            {
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else if line.starts_with("@@") {
                Style::default()
                    .fg(theme.filter_match)
                    .add_modifier(Modifier::BOLD)
            } else if line.starts_with('+') {
                Style::default().fg(theme.file_exec)
            } else if line.starts_with('-') {
                Style::default().fg(theme.status_error)
            } else {
                Style::default().fg(theme.fg)
            };
            Line::from(Span::styled(format!(" {}", line), style))
        })
        .collect()
}
