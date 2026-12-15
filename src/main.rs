/* 
 
 main.rs - v0.1.1-beta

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

/* needed modules */
mod entry_discoverer;
mod entry_indexer;
mod config_parser;
mod menu_builder;
mod logger;

/* dependencies */
use crate::{
    
    config_parser::config_parse as config_parse

};

/* embedded strings */
const CONFIG_DIRECTORY: &str = 
 
    ".lindexer"

;

const CONFIG_FILE: &str = 

    "lindexer.toml"
    
;

/* main execution flux */
fn main() {

    config_parse(CONFIG_DIRECTORY, CONFIG_FILE, false);

}