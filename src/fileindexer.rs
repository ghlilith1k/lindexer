/* 
 
 fileindexer.rs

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
use std::fs;

// file indexer
pub fn index(vectype: &str, source: &Vec<String>, target: &str) {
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
    if source.len() == 1 {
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