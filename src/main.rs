// lindexer, a CLI file by-type sorter/indexer (soon with online capabilities), written in Rust.
// Copyright (C) 2026 ghlilith1k

// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation; either version 2 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License along
// with this program; if not, write to the Free Software Foundation, Inc.,
// 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

// dependencies
use std::{
    io::Write,
    fs,
    fs::{OpenOptions,File},
    env,
    path::{Path,PathBuf}
};
use crossterm::{
    event::{read, Event, KeyCode},
    terminal
};
use chrono::{Local, Timelike};
use glob::glob;

// embedded strings
const CONFIG_FILE: &str = ".config/lindexer/config.conf";
const CONFIG_DIR: &str = ".config/lindexer";
const LOG_FILE: &str = ".config/lindexer/logs.txt";

// embedded files
const CONFIG_FILE_EXAMPLE: &str = include_str!("config.conf");

// main thread
fn main() -> Result<(), std::io::Error>  {
    
    // all the parsing stuff
    let mut filevectors = Sort {
        mp3files: [].to_vec(),
        mp4files: [].to_vec(),
        pngfiles: [].to_vec()
    };
    let mut index = Log {
        log_index: "".to_string()
    };
    let config = if Config::validate(CONFIG_FILE) {
        Config::parse(CONFIG_FILE.to_string())
    } else {
        Config::create(CONFIG_DIR, CONFIG_FILE, CONFIG_FILE_EXAMPLE);
        return Ok(())
    };
    let logging = config.logging;
    let mut sortdir = config.sortdir;
    let mp3dir = config.mp3dir;
    let mp4dir = config.mp4dir;
    let pngdir = config.pngdir;
    if sortdir == "".to_string() {
        sortdir = "none".to_string()
    }

    // ----------| THE ACTUAL CODE |----------
    Input::start();
    println!("lindexer v0.0.3-alpha\r\nCopyright (C) 2026 ghlilith1k\r\ncheck https://github.com/ghlilith1k/lindexer for details\r\n\nq: quit, h: help, c: check config, s: sort\r\n");
    loop {
        match Input::check() {
            'q' => { break }
            'h' => { 
                println!("index:\r\n\x20 quit (q): terminates the program\r\n\x20 help (h): prints this message\r\n\x20 check config (c): checks config variables applied at runtime\r\n\x20 sort (s): sorts files in specified directory\r\n");
                break
            }
            'c' => { 
                println!("logging = {}\r\nsortdir = {}\r\nmp3dir = {}\r\nmp4dir = {}\r\npngdir = {}\r\n", 
                logging, sortdir, mp3dir, mp4dir, pngdir
                );
                break
                if sortdir == "none" {
                    println!("no sortdir defined, please define it in ~/.config/lindexer/config.conf\r\nremember, it has to be inside another directory\r\n");
                    break
                }
            }
            's' => {
                filevectors.sort(&sortdir);
                Sort::index("mp3", &filevectors.mp3files, &mp3dir.trim());
                Sort::index("mp4", &filevectors.mp4files, &mp4dir.trim());
                Sort::index("png", &filevectors.pngfiles, &pngdir.trim());
                break

            }
            _ => {}
        }
    }
    // ----------| END |----------

    Input::stop();
    println!("exiting");
    Log::writelog(LOG_FILE, &index)
    
}

// config implementations
struct Config {
    logging: bool,
    sortdir: String,
    mp3dir: String,
    mp4dir: String,
    pngdir: String
}
impl Config {
    
    // config parser
    fn parse(path: String) -> Config {
        let mut logging = false;
        let mut base = String::new();
        let mut sortdir = String::new();
        let mut mp3dir = String::new();
        let mut mp4dir = String::new();
        let mut pngdir = String::new();
        let home = env::var_os("HOME").expect("HOME not set");
        let config_file = PathBuf::from(home).join(path);
        match fs::read_to_string(config_file) {
            Ok(config) => {
                for line in config.lines() {
                    let Some((variable, value)) = line.split_once('=') else {
                        continue
                    };
                    match variable.trim() {
                        "logging" => {
                            if value.trim() == "true" {
                                logging = true
                            }
                        }
                        "sortdir" => { sortdir.push_str(value) }
                        "mp3dir" => { mp3dir.push_str(value) }
                        "mp4dir" => { mp4dir.push_str(value) }
                        "pngdir" => { pngdir.push_str(value) }
                        "base" => { base.push_str(value) }
                        _ => {}
                    }
                }
            }
            Err(error) => { 
                println!("couldn't read config file contents: {}\r\n", error);
            }
        }
        return Config { 
            logging: logging,
            sortdir: sortdir, 
            mp3dir: mp3dir,
            mp4dir: mp4dir,
            pngdir: pngdir
        }
    }
    
    // config validator
    fn validate(path: &str) -> bool {
        let home = env::var_os("HOME").expect("HOME not set");
        let config_file = PathBuf::from(home).join(path);
        Path::new(&config_file).is_file()
    }
    
    // config creators
    fn create(dir: &str, file: &str, example: &str) {
        let home = env::var_os("HOME").expect("HOME not set");
        let config_dir = PathBuf::from(&home).join(dir);
        let config_file = PathBuf::from(&home).join(file);
        loop {
            if config_dir.is_dir() {
                match File::create(&config_file) {
                    Ok(_) => {
                        fs::write(config_file, example).expect("failed to write to file");
                        println!("successfully created config file, relaunch lindexer\r\n");
                        break
                    }
                    Err(error) => {
                        println!("couldn't create config file: {}\r\n", error);
                        break
                    }
                }
            } else {
                match fs::create_dir_all(&config_dir) {
                    Ok(_) => {
                        println!("successfully create config directory\r\n")
                    }
                    Err(error) => {
                        println!("couldn't create config directory: {}\r\n", error);
                        break
                    }
                }
            }
        }
    }

}

// logging
struct Log {
    log_index: String,
}
impl Log {
    
    // adds log
    fn printlog(&mut self, message: String, logging: bool) {
    let now = Local::now();
    let message = format!("[{:02}:{:02}:{:02}] {}", now.hour(), now.minute(), now.second(), message);
    println!("{}\r\n", message);
    if logging {
        self.log_index.push_str(&message);
    }
    }
    
    // writes logs to file
    fn writelog(file: &str, strings: &Log) -> std::io::Result<()> {
        let home = env::var_os("HOME").expect("HOME not set");
        let target = PathBuf::from(home).join(file);
        let mut final_target = OpenOptions::new().create(true).append(true).open(target)?;
        final_target.write_all(strings.log_index.as_bytes())
    }

}

struct Input {}
impl Input {
    
    // starts raw mode
    fn start() {
        match terminal::enable_raw_mode() {
            Ok(_) => {}
            Err(error) => { println!("failed to enable raw mode: {}", error); return }
        }
    }
    
    // stops raw mode
    fn stop() {
        match terminal::disable_raw_mode() {
            Ok(_) => {}
            Err(error) => { println!("failed to disable raw mode: {}", error); return }
        }
    }
    
    // checks current char
    fn check() -> char {
        if let Ok(Event::Key(current)) = read() {
            if current.code == KeyCode::Char('q') {
                return 'q'
            } else if current.code == KeyCode::Char('h') {
                return 'h'
            } else if current.code == KeyCode::Char('c') {
                return 'c'
            } else if current.code == KeyCode::Char('s') {
                return 's'
            } else { return '_' }
        } else {
            return '_'
        }
    }

}

// sorting
struct Sort {
    mp3files: Vec<String>,
    mp4files: Vec<String>,
    pngfiles: Vec<String>
}
impl Sort {

    // file fetching
    fn sort(&mut self, directory: &str) {
        let mut mp3vector: Vec<String> = Vec::new();
        let mut mp4vector: Vec<String> = Vec::new();
        let mut pngvector: Vec<String> = Vec::new();
        if Path::new(directory.trim()).is_dir() {
            let sortdir = format!("{}/*", directory.trim());
            for entry in glob(&sortdir).unwrap() {
                match entry {
                    Ok(file) => {
                        let file = file.to_string_lossy();
                        if file.ends_with(".mp3") {
                            mp3vector.push(file.to_string())
                        } else if file.ends_with(".mp4") {
                            mp4vector.push(file.to_string())
                        } else if file.ends_with(".png") {
                            pngvector.push(file.to_string())
                        }
                    }
                    Err(error) => { println!("couldn't get entries: {}", error) }
                }
            }
        } else {
            println!("sorting directory directory not found\r\n")
        }
        // return Sort { mp3files: mp3vector, mp4files: mp4vector, pngfiles: pngvector }
        self.mp3files.push(mp3vector.into_iter().collect());
        self.mp4files.push(mp4vector.into_iter().collect());
        self.pngfiles.push(pngvector.into_iter().collect())
    }

    // file indexing
    fn index(vectype: &str, source: &Vec<String>, target: &str) {
        if source.len() == 1 {
            match vectype {
                "mp3" => { println!("no audio files to sort\r\n") }
                "mp4" => { println!("no video files to sort\r\n") }
                "png" => { println!("no image files to sort\r\n") }
                _ => {}
            }
            return
        }
        let mut counter = 0;
        for file in source {
            let filename = file.split('/').last().unwrap();
            let mut filetarget = String::new();
            filetarget.push_str(target);
            filetarget.push_str("/");
            filetarget.push_str(filename);
            match fs::copy(file, &filetarget) {
                Ok(_) => { 
                    match fs::remove_file(file) {
                        Ok(_) => {
                            println!("{} moved to {} successfully\r\n", file, filetarget);
                            counter += 1
                        }
                        Err(error) => { println!("{} got copied but didn't got cleaned properly\r\n", error) }
                    }
                }
                Err(error) => { println!("couldn't move {} to {}: {}\r\n", file, filetarget, error) }
            }

        }
        if counter == source.len() {
            match vectype {
                "mp3" => { println!("{} audio files moved successfully\r\n", counter) }
                "mp4" => { println!("{} video files moved successfully\r\n", counter) }
                "png" => { println!("{} image files moved successfully\r\n", counter) }
                _ => {}
            }
        }
    }
}
