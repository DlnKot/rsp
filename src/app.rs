use std::fs::File;
use std::path::PathBuf;
use std::{io::BufReader, time::Duration};
use crossterm::event::{self, KeyCode, Event};
use ratatui::{text::Line, widgets::Block};
use rodio::{Decoder, Sink};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;


pub struct App {
    should_quit: bool,
    name: String,
    sink: Sink,
    music_sourses: Vec<PathBuf>,
    current_index: usize,
}

impl App {
    pub fn new(
        sink: Sink, 
        music_sourses: Vec<PathBuf>
    ) -> Self {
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
        let block = Block::bordered().title(Line::from(String::from(&self.name)).alignment(ratatui::layout::HorizontalAlignment::Left));
        frame.render_widget(block, frame.area());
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
                                                    }, 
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
            eprintln!("Trying to play: {:?}", path);
            let file = BufReader::new(File::open(path)?);
            let source = Decoder::new(file)?;
            self.sink.stop();
            self.sink.append(source);
            self.sink.play();
            eprintln!("Sink paused: {}, empty: {}", self.sink.is_paused(), self.sink.empty());
        }
        Ok(())
    }
}
