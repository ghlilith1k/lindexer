/* 
 
 configparser.rs

 lindexer, a CLI file by-type sorter/indexer (soon with online capabilities), written in Rust.
 Copyright (C) 2026 ghlilith1k

 This program is free software; you can redistribute it and/or modify
 it under the terms of the GNU General Public License as published by
 the Free Software Foundation; version 2 of the License only.

 This program is distributed in the hope that it will be useful,
 but WITHOUT ANY WARRANTY; without even the implied warranty of
 MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 GNU General Public License for more details.

 You should have received a copy of the GNU General Public License along
 with this program; if not, write to the Free Software Foundation, Inc.,
 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

*/

// dependencies
use std::{
    env,
    fs,
    path::PathBuf
};

// config parser
#[derive(Debug)]
pub struct Config {
    pub logging: bool,
    pub debug: bool,
    pub base: String,
    pub sortdir: String,
    pub mp3dir: String,
    pub mp4dir: String,
    pub pngdir: String
}
pub fn parse(path: &str) -> Config {
    let mut logging = false;
    let mut debug = false;
    let mut base = String::new();
    let mut sortdir = String::from(base.clone());
    let mut mp3dir = String::from(base.clone());
    let mut mp4dir = String::from(base.clone());
    let mut pngdir = String::from(base.clone());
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
                    "debug" => {
                        if value.trim() == "true" {
                            debug = true
                        }
                    }
                    "base" => { base = value.trim().to_string(); }
                    "sortdir" => { sortdir.push_str(value) }
                    "mp3dir" => { mp3dir.push_str(value) }
                    "mp4dir" => { mp4dir.push_str(value) }
                    "pngdir" => { pngdir.push_str(value) }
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
        debug: debug,
        base: base.trim().to_string(),
        sortdir: sortdir.trim().to_string(),
        mp3dir: mp3dir.trim().to_string(),
        mp4dir: mp4dir.trim().to_string(),
        pngdir: pngdir.trim().to_string()
    }
}
