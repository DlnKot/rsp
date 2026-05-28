use crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::text::Text;
use ratatui::widgets::{Borders, Paragraph, Widget};
use ratatui::{text::Line, widgets::Block};
use rodio::{Decoder, Sink};
use std::fs::File;
use std::path::PathBuf;
use std::thread::current;
use std::{io::BufReader, time::Duration};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct App {
    should_quit: bool,
    name: String,
    sink: Sink,
    music_sourses: Vec<PathBuf>,
    current_index: usize,
}

impl App {
    pub fn new(sink: Sink, music_sourses: Vec<PathBuf>) -> Self {
        Self {
            should_quit: false,
            name: "RSP".to_string(),
            sink,
            music_sourses,
            current_index: 0,
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
        self.play_current()?;
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        let area = frame.area();
        let main_block = Block::bordered().title(self.name.as_str());

        frame.render_widget(main_block.clone(), area);

        let inner = main_block.inner(area);

        let chunks = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(inner);

        let current_title = self
            .music_sourses
            .get(self.current_index)
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Unknown");

        let title_block = Block::new().borders(Borders::BOTTOM);

        let title = Paragraph::new(current_title)
            .block(title_block)
            .alignment(Alignment::Center);

        frame.render_widget(title, chunks[0]);

        let content = Paragraph::new("content");

        frame.render_widget(content, chunks[1]);
    }

    fn handle_events(&mut self) -> Result<()> {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == crossterm::event::KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => self.should_quit = true, // Quit
                        KeyCode::Char('p') => {
                            if self.sink.is_paused() {
                                self.sink.play();
                            } else {
                                self.sink.pause();
                            }
                        }
                        KeyCode::Up => {
                            if self.current_index > 0 {
                                self.current_index -= 1;
                                self.play_current()?;
                            }
                        }
                        KeyCode::Down => {
                            if self.current_index + 1 < self.music_sourses.len() {
                                self.current_index += 1;
                                self.play_current()?;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    fn play_current(&self) -> Result<()> {
        if let Some(path) = self.music_sourses.get(self.current_index) {
            let file = BufReader::new(File::open(path)?);
            let source = Decoder::new(file)?;
            self.sink.stop();
            self.sink.append(source);
            self.sink.play();
        }
        Ok(())
    }
}
