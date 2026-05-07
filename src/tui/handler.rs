use crate::tui::app::{App, AppResult, CurrentField};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::application::generator::TemplateGenerator;
use std::env;

pub async fn handle_key_events(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    if app.show_popup {
        if key_event.code == KeyCode::Enter || key_event.code == KeyCode::Esc {
            app.show_popup = false;
        }
        return Ok(());
    }

    match key_event.code {
        KeyCode::Esc => {
            app.quit();
        }
        KeyCode::Char('c') | KeyCode::Char('C') => {
            if key_event.modifiers == KeyModifiers::CONTROL {
                app.quit();
            }
        }
        KeyCode::Tab => {
            app.next_field();
        }
        KeyCode::BackTab => {
            app.prev_field();
        }
        KeyCode::Enter => {
            match app.current_field {
                CurrentField::Database => app.update_database(),
                CurrentField::Auth => app.update_auth(),
                CurrentField::Encryption => app.update_encryption(),
                CurrentField::UserDomain => app.toggle_user_domain(),
                CurrentField::LoginSystem => app.toggle_login_system(),
                CurrentField::Docs => app.toggle_docs(),
                CurrentField::Submit => {
                    let generator = TemplateGenerator::new(app.config.clone(), env::current_dir()?);
                    match generator.generate().await {
                        Ok(_) => {
                            app.message = format!("Project '{}' generated!", app.config.metadata.name);
                            app.show_popup = true;
                        }
                        Err(e) => {
                            app.message = format!("Error: {}", e);
                            app.show_popup = true;
                        }
                    }
                }
                _ => {}
            }
        }
        KeyCode::Char(c) => {
            match app.current_field {
                CurrentField::ProjectName => {
                    app.config.metadata.name.push(c);
                }
                CurrentField::ProjectDescription => {
                    app.config.metadata.description.push(c);
                }
                _ => {}
            }
        }
        KeyCode::Backspace => {
            match app.current_field {
                CurrentField::ProjectName => {
                    app.config.metadata.name.pop();
                }
                CurrentField::ProjectDescription => {
                    app.config.metadata.description.pop();
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}
