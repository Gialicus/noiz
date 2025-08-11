use std::fs;
use std::path::Path;
use rodio::{Decoder, OutputStreamBuilder, Sink, Source};
use inquire::MultiSelect;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎵 Select the audio files to play");
    
    let audio_files = find_audio_files("assets")?;
    
    if audio_files.is_empty() {
        println!("❌ No audio files found in 'assets/'");
        return Ok(());
    }
    
    let file_names: Vec<String> = audio_files.iter()
        .map(|path| Path::new(path).file_name().unwrap().to_str().unwrap().to_string())
        .collect();
    
    let selected_indices = MultiSelect::new("Select files:", file_names)
        .prompt()?;
    
    if selected_indices.is_empty() {
        println!("No files selected.");
        return Ok(());
    }
    
    let stream_handle = OutputStreamBuilder::open_default_stream()?;
    let mut sinks = Vec::new();
    
    println!("\n▶️  Starting playback...");
    
    for selected_name in selected_indices {
        let full_path = audio_files.iter()
            .find(|path| Path::new(path).file_name().unwrap().to_str().unwrap() == selected_name)
            .unwrap();
        
        println!("🎵 {}", selected_name);
        
        let file = std::fs::File::open(full_path)?;
        let source = Decoder::try_from(file)?;
        let sink = Sink::connect_new(&stream_handle.mixer());
        
        sink.append(source.repeat_infinite());
        sinks.push(sink);
    }
    
    println!("\n⏹️  Press Ctrl+C to stop");

    if let Some(first_sink) = sinks.first() {
        first_sink.sleep_until_end();
    }
    
    Ok(())
}

fn find_audio_files(dir: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut files = Vec::new();
    
    if !Path::new(dir).exists() {
        return Ok(files);
    }
    
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    match ext_str.to_lowercase().as_str() {
                        "wav" | "mp3" | "flac" | "ogg" | "m4a" => {
                            files.push(path.to_string_lossy().to_string());
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    
    files.sort();
    Ok(files)
}