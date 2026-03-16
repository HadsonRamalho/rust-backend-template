pub mod application;
pub mod domain;
pub mod tui;

use crate::tui::app::{App, AppResult};
use crate::tui::event::{Event, EventHandler};
use crate::tui::handler::handle_key_events;
use crate::tui::terminal::Tui;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

#[tokio::main]
async fn main() -> AppResult<()> {
    let mut app = App::new();

    let backend = CrosstermBackend::new(io::stdout());
    let terminal = Terminal::new(backend)?;
    let mut tui = Tui::new(terminal);
    tui.init()?;

    let mut events = EventHandler::new(250);

    while app.running {
        tui.draw(&mut app)?;

        match events.next().await {
            Some(Event::Tick) => app.tick(),
            Some(Event::Key(key_event)) => handle_key_events(key_event, &mut app).await?,
            Some(Event::Mouse(_)) => {}
            Some(Event::Resize(_, _)) => {}
            None => {}
        }
    }

    tui.exit()?;
    Ok(())
}
