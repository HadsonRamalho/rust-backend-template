use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::tui::app::{App, CurrentField};

pub fn render(app: &mut App, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(frame.area());

    let title = Paragraph::new("Backend Builder - Template Generator")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, chunks[0]);

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(chunks[1]);

    render_input(frame, main_chunks[0], "Project Name", &app.config.metadata.name, app.current_field == CurrentField::ProjectName);
    render_input(frame, main_chunks[1], "Description", &app.config.metadata.description, app.current_field == CurrentField::ProjectDescription);
    render_option(frame, main_chunks[2], "Database", &format!("{:?}", app.config.database), app.current_field == CurrentField::Database);
    render_option(frame, main_chunks[3], "Auth", &format!("{:?}", app.config.auth), app.current_field == CurrentField::Auth);
    render_option(frame, main_chunks[4], "Include Documentation", if app.config.include_docs { "Yes" } else { "No" }, app.current_field == CurrentField::Docs);
    
    let submit_style = if app.current_field == CurrentField::Submit {
        Style::default().fg(Color::Black).bg(Color::Green)
    } else {
        Style::default().fg(Color::Green)
    };
    let submit = Paragraph::new(" [ GENERATE BACKEND ] ")
        .style(submit_style)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(submit, main_chunks[5]);

    let footer = Paragraph::new("TAB to switch fields | ENTER to toggle/submit | ESC to quit")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, chunks[2]);

    if app.show_popup {
        let area = centered_rect(60, 20, frame.area());
        let popup = Paragraph::new(app.message.as_str())
            .block(Block::default().title("Message").borders(Borders::ALL).border_style(Style::default().fg(Color::Yellow)))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        frame.render_widget(Clear, area);
        frame.render_widget(popup, area);
    }
}

fn render_input(frame: &mut Frame, area: Rect, label: &str, value: &str, active: bool) {
    let style = if active {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let p = Paragraph::new(value)
        .block(Block::default().title(label).borders(Borders::ALL).border_style(style));
    frame.render_widget(p, area);
}

fn render_option(frame: &mut Frame, area: Rect, label: &str, value: &str, active: bool) {
    let style = if active {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let p = Paragraph::new(format!("< {} >", value))
        .block(Block::default().title(label).borders(Borders::ALL).border_style(style));
    frame.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
