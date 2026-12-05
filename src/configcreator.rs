/* 
 
 configcreator.rs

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

// dependencies
use std::{
    fs,
    env,
    fs::File,
    path::PathBuf
};

// config creator
pub fn create(dir: &str, file: &str, example: &str) {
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