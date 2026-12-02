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

// embedded strings
const CONFIG_FILE: &str = ".config/lindexer/config.conf";
const CONFIG_DIR: &str = ".config/lindexer";
const LOG_FILE: &str = ".config/lindexer/logs.txt";
const CONFIG_FILE_EXAMPLE: &str = include_str!("config.conf");

// embedded scripts
mod configcreator;
mod configparser;
mod configvalidator;
mod fileindexer;
mod filesorter;
mod inputchecker;
mod inputstarter;
mod inputstopper;
mod logprinter;
mod logwriter;

// main thread
fn main() {
    
    // all the parsi Result<(), std::io::Error> ng stuff
    let mut filevectors = filesorter::Sort {
        mp3files: [].to_vec(),
        mp4files: [].to_vec(),
        pngfiles: [].to_vec()
    };
    if configvalidator::validate(CONFIG_FILE) == false {
        return
    }
    let config = configparser::Config {
        logging: false,
        sortdir: String::new(),
        mp3dir: String::new(),
        mp4dir: String::new(),
        pngdir: String::new()
    };
    let mut index = logprinter::Log {
        log_index: "".to_string()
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
    inputstarter::start();
    println!("lindexer v0.0.3-alpha\r\nCopyright (C) 2026 ghlilith1k\r\ncheck https://github.com/ghlilith1k/lindexer for details\r\n\nq: quit, h: help, c: check config, s: sort\r\n");
    loop {
        match inputchecker::check() {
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
                filesorter::sort(sortdir);
                fileindexer::index("mp3", &filevectors.mp3files, &mp3dir.trim());
                fileindexer::index("mp4", &filevectors.mp4files, &mp4dir.trim());
                fileindexer::index("png", &filevectors.pngfiles, &pngdir.trim());
                break

            }
            _ => {}
        }
    }
    // ----------| END |----------

    inputstopper::stop();
    println!("exiting");
    
}
