/* 
 
 main.rs - v0.2.0-beta (testing only, not finished)

 SPDX-License-Identifier: GPL-2.0-only

*/

/* needed modules */
mod configparser;
mod screenclearer;

/* dependencies */
use crate::{
    
    configparser::Config as Config,
    screenclearer::screen_clear as screen_clear

};

/* constants */
const CONFIG_DIRECTORY_PATH: &str = "/.lindexer";
const CONFIG_FILE_PATH: &str = "/lindexer.toml";
const CONFIG_FILE_STRINGS: &str = include_str!("lindexer.toml");

/* main execution flux */
fn main() {

    screen_clear();
    Config::create(CONFIG_DIRECTORY_PATH, CONFIG_FILE_PATH, CONFIG_FILE_STRINGS);
    Config::parse(CONFIG_DIRECTORY_PATH, CONFIG_FILE_PATH)

}

/* EOF */