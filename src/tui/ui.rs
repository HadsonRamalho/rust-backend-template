use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::tui::app::{App, CurrentField};

pub fn render(app: &mut App, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(1),
            ]
            .as_ref(),
        )
        .split(frame.area());

    let title = Paragraph::new("BACKEND BUILDER")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    frame.render_widget(title, chunks[0]);

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(chunks[1]);

    render_row(
        frame,
        main_chunks[0],
        "Name",
        &app.config.metadata.name,
        app.current_field == CurrentField::ProjectName,
    );
    render_row(
        frame,
        main_chunks[1],
        "Desc",
        &app.config.metadata.description,
        app.current_field == CurrentField::ProjectDescription,
    );
    render_row(
        frame,
        main_chunks[2],
        "DB",
        &format!("{:?}", app.config.database),
        app.current_field == CurrentField::Database,
    );
    render_row(
        frame,
        main_chunks[3],
        "Auth",
        &format!("{:?}", app.config.auth),
        app.current_field == CurrentField::Auth,
    );
    render_row(
        frame,
        main_chunks[4],
        "Enc",
        &format!("{:?}", app.config.encryption),
        app.current_field == CurrentField::Encryption,
    );
    render_row(
        frame,
        main_chunks[5],
        "User Domain",
        if app.config.include_user_domain {
            "Included"
        } else {
            "Excluded"
        },
        app.current_field == CurrentField::UserDomain,
    );
    render_row(
        frame,
        main_chunks[6],
        "Login System",
        if app.config.include_login {
            "Included"
        } else {
            "Excluded"
        },
        app.current_field == CurrentField::LoginSystem,
    );
    render_row(
        frame,
        main_chunks[7],
        "Docs",
        if app.config.include_docs { "Yes" } else { "No" },
        app.current_field == CurrentField::Docs,
    );

    let submit_style = if app.current_field == CurrentField::Submit {
        Style::default().fg(Color::Black).bg(Color::Green)
    } else {
        Style::default().fg(Color::Green)
    };
    let submit = Paragraph::new(" [ GENERATE ] ")
        .style(submit_style)
        .alignment(Alignment::Center);
    frame.render_widget(submit, main_chunks[8]);

    let footer = Paragraph::new("TAB: next | ENTER: toggle | ESC: quit")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, chunks[2]);

    if app.show_popup {
        let area = centered_rect(50, 15, frame.area());
        let popup = Paragraph::new(app.message.as_str())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::LightGreen)),
            )
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        frame.render_widget(Clear, area);
        frame.render_widget(popup, area);
    }
}

fn render_row(frame: &mut Frame, area: Rect, label: &str, value: &str, active: bool) {
    let style = if active {
        Style::default().fg(Color::LightGreen)
    } else {
        Style::default().fg(Color::Gray)
    };

    let label_span =
        Paragraph::new(format!("{:>15}: ", label)).style(Style::default().fg(Color::White));
    let value_span = Paragraph::new(value).style(style);

    let row_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(18), Constraint::Min(0)].as_ref())
        .split(area);

    frame.render_widget(label_span, row_chunks[0]);
    frame.render_widget(value_span, row_chunks[1]);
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
