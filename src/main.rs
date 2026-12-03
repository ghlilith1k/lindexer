/* 
 
 lindexer, a CLI file by-type sorter/indexer (soon with online capabilities), written in Rust.
 Copyright (C) 2026 ghlilith1k

 This program is free software; you can redistribute it and/or modify
 it under the terms of the GNU General Public License as published by
 the Free Software Foundation; either version 2 of the License, or
 (at your option) any later version.

 This program is distributed in the hope that it will be useful,
 but WITHOUT ANY WARRANTY; without even the implied warranty of
 MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 GNU General Public License for more details.

 You should have received a copy of the GNU General Public License along
 with this program; if not, write to the Free Software Foundation, Inc.,
 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

*/

// embedded strings
const CONFIG_FILE: &str = 
    ".config/lindexer/config.conf"
;
const CONFIG_DIR: &str = 
    ".config/lindexer"
;
const LOG_FILE: &str = 
    ".config/lindexer/logs.txt"
;
const CONFIG_FILE_EXAMPLE: &str = include_str!(
    "config.conf"
);
const INITIAL_MESSAGE: &str = 
    "lindexer v0.1.0-beta\r
    \rCopyright (C) 2026 ghlilith1k\r
    \rcheck https://github.com/ghlilith1k/lindexer for details\r\n
    \rq: quit, h: help, c: check config, s: sort\r\n"
;
const HELP_MESSAGE: &str = 
    "index:\r
    \r\x20- quit         (q): terminates the program.\r
    \r\x20- help         (h): prints this message.\r
    \r\x20- check config (c): checks config variables applied at runtime.\r
    \r\x20- sort         (s): sorts files in specified directory.\r\n"
;
const SORTDIR_MESSAGE: &str = 
    "no sortdir defined, please define it in ~/.config/lindexer/config.conf\r
    \rremember, it has to be inside another directory\r\n"
;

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
    
    // all the parsing stuff
    if configvalidator::validate(CONFIG_FILE) == false {
        return
    }
    let mut index = logprinter::Log {
        log_index: "".to_string()
    };
    let config = configparser::Config {
        logging: false,
        sortdir: String::new(),
        mp3dir: String::new(),
        mp4dir: String::new(),
        pngdir: String::new()
    };
    let mut filevectors = filesorter::Sort {
        mp3files: [].to_vec(),
        mp4files: [].to_vec(),
        pngfiles: [].to_vec()
    };
    
    let logging = config.logging;
    let mut sortdir = config.sortdir;
    let mp3dir = config.mp3dir;
    let mp4dir = config.mp4dir;
    let pngdir = config.pngdir;
    if sortdir == "".to_string() {
        sortdir = "none".to_string()
    }

    // ----------| START EXECUTION |----------
    inputstarter::start();
    println!("{}", INITIAL_MESSAGE);
    loop {
        match inputchecker::check() {
            'q' => { break }
            'h' => { 
                println!("{}", HELP_MESSAGE);
                break
            }
            'c' => { 
                println!(
                    "logging = {}\r
                    \rsortdir = {}\r
                    \rmp3dir = {}\r
                    \rmp4dir = {}\r
                    \rpngdir = {}\r\n", 
                    logging, 
                    sortdir, 
                    mp3dir, 
                    mp4dir, 
                    pngdir
                );
                break
                if sortdir == "none" {
                    println!("{}", SORTDIR_MESSAGE);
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
    // ----------| END EXECUTION |----------

    inputstopper::stop();
    println!("exiting");
    
}
