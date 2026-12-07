/* 
 
 main.rs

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
mod screenclearer;

// imports
use crate::{
    configcreator::create as create_config,
    configparser::parse as parse_config,
    configvalidator::validate as validate_config,
    fileindexer::index as index_files,
    filesorter::sort as sort_files,
    inputchecker::check as input,
    inputstarter::start as start_input,
    inputstopper::stop as stop_input,
    logprinter::printlog as print_log,
    logwriter::writelog as write_log,
    logprinter::Log as logvector,
    configparser::Config as confvector,
    filesorter::Sort as filevector,
    screenclearer::clear as clear_screen
};

// embedded strings
const LOGO: &str = 
    "                    ____\r
    \r       ------##### /___/________\r
    \r     -------##### /            /\r
    \r   --------##### /  Lindexer  /\r
    \r ---------##### /____________/\r\n"
;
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
    \rCopyright (C) 2026 ghlilith1k (GNU/GPLv2 only)\r
    \rcheck https://github.com/ghlilith1k/lindexer for details\r\n"
;
const KEYBINDS: &str = 
    "q: quit, h: help, c: check config, s: sort\r\n"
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
    \rremember, it has to be inside another directory\r"
;

// main thread
fn main() {
    
    // all the parsing stuff
    if validate_config(CONFIG_FILE) == false {
        create_config(CONFIG_DIR, CONFIG_FILE, CONFIG_FILE_EXAMPLE);
        return
    }
    let config = parse_config(CONFIG_FILE);

    // ----------| START EXECUTION |----------
    clear_screen();
    start_input();
    println!("{}\n{}\n{}", INITIAL_MESSAGE,LOGO,KEYBINDS);
    loop {
        match input() {
            'q' => { break }
            'h' => { 
                println!("{}", HELP_MESSAGE);
                break
            }
            'c' => { 
                println!(
                    "logging = {}\r
                    \rdebug = {}\r
                    \rsortdir = {}\r
                    \rmp3dir = {}\r
                    \rmp4dir = {}\r
                    \rpngdir = {}\r\n", 
                    config.logging, 
                    config.debug,
                    config.sortdir, 
                    config.mp3dir,
                    config.mp4dir, 
                    config.pngdir
                );
                break
                if config.sortdir == "none" {
                    println!("{}", SORTDIR_MESSAGE);
                    break
                }
            }
            's' => {
                if config.debug {
                    println!("{:?}", config)
                }
                let files = sort_files(config.sortdir);
                index_files("mp3", &files.mp3files, &config.mp3dir.trim());
                index_files("mp4", &files.mp4files, &config.mp4dir.trim());
                index_files("png", &files.pngfiles, &config.pngdir.trim());
                break

            }
            _ => {}
        }
    }
    // ----------| END EXECUTION |----------

    stop_input();
    println!("exiting");
    // write_log(LOG_FILE, logvector);
    
}
