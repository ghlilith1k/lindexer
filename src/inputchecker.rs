/* 
 
 inputchecker.rs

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
use crossterm::{
    event::{
        read,
        Event,
        KeyCode
    }
};

// input checker
pub fn check() -> char {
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