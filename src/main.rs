use std::path::PathBuf;
use rodio::{OutputStream, Sink};
mod app;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let (stream, stream_handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&stream_handle).unwrap();

    let music_sources = vec![
        PathBuf::from("/Users/a1111/Downloads/music.mp3"),
    ];

    let mut app = app::App::new(sink, music_sources); 
    ratatui::run(|terminal| app.run(terminal))?;
    
    drop(stream);
    Ok(())
}


