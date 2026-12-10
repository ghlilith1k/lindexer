/* 
 
 filesorter.rs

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
use std::path::Path;
use glob::glob;
// use crate::configparser::Config;

// file sorter
pub struct Sort {
    pub mp3files: Vec<String>,
    pub mp4files: Vec<String>,
    pub pngfiles: Vec<String>
}
pub fn sort(directory: String) -> Sort {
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
        println!("sorting directory directory not found,\r\nplease run lindexer inside base directory.\r\n",  );
    }
    return Sort { 
        mp3files: mp3vector,
        mp4files: mp4vector,
        pngfiles: pngvector
    }
}
