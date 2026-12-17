use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

use crate::event::{AppEvent, Event, EventHandler};

pub(crate) struct App {
    running: bool,
    events: EventHandler,
}

impl App {
    pub(crate) fn new() -> Self {
        Self {
            running: true,
            events: EventHandler::new(),
        }
    }

    pub(crate) async fn run(mut self, mut terminal: DefaultTerminal) -> crate::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.handle_tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event) if key_event.is_press() => {
                        self.handle_key_event(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Quit => self.quit(),
                },
            }
        }
        Ok(())
    }

    pub(crate) fn handle_tick(&self) {}

    pub(crate) fn handle_key_event(&mut self, event: KeyEvent) -> crate::Result<()> {
        match event.code {
            KeyCode::Char('c' | 'C') if event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            _ => {}
        }

        Ok(())
    }

    pub(crate) fn quit(&mut self) {
        self.running = false;
    }
}
