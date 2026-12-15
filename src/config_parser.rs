/* 
 
 config_parser.rs - v0.1.1-beta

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

/* dependencies */
use std::{
    
    env,
    fs,
    fs::File,
    path::Path

};

/* embedded strings */
const CONFIG_FILE: &str = include_str!("lindexer.toml");

/* execution flux */
pub fn config_parse(config_dir: &str, config: &str, debug: bool) {

    /* paths initalization */
    let config_directory = env::var_os("HOME").unwrap();
    let config_directory = config_directory.to_str().unwrap();
    let mut config_directory = config_directory.to_string();
    config_directory += "/";
    config_directory += config_dir;
    let config_directory = config_directory.trim();
    let mut config_file = String::new();
    config_file += &config_directory;
    config_file += "/";
    config_file += config;
    let config_file = config_file.trim();

    /* checks if both config directory and config file exists, if they don't, the creates them */
    loop {
        
        if Path::new(config_directory).is_dir() {

            if Path::new(config_file).is_file() {

                break

            } else {

                match File::create(config_file) {

                    Ok(_) => { 
                    
                        fs::write(config_file, CONFIG_FILE);
                        println!(
                            
                            "config file create successfully\r\nedit {} to customize lindexer",
                            config_file
                        
                        );
                        break
                    
                    }
                    
                    Err(error) => {

                        println!(
                            
                            "couldn't create config file: {}",
                            error
                        
                        );
                        return

                    }

                }

            }

        } else {

            match fs::create_dir(config_directory) {

                Ok(_) => {

                    println!(
                        
                        "config directory create successfully\r\nall configurations are located in {}",
                        config_directory
                    
                    )

                }

                Err(error) => {

                    println!(
                        
                        "couldn't create config directory: {}",
                        error
                    
                    )

                }

            }

        }

    }

    /* variables initalization */
    let mut main_directory = String::new();
    let mut other_directories: Vec<String> = Vec::new();
    let mut assigned_types: Vec<String> = Vec::new();

    /* parses config file */
    match fs::read_to_string(config_file) {

        Ok(contents) => {
            
            for line in contents.lines() {

                let mut section = String::new();
                
                if line.starts_with('[') && line.ends_with(']') {

                    let name = &line[1..line.len() -1];
                    section.push_str(name);

                }

                if !line.starts_with('[') {
                
                    let (variable, value) = line.split_once('=').unwrap();
                    let variable = variable.trim();
                    let value = value.trim();
                    println!("{}\n{}", variable, value);
                    if variable == "main_directory" {
                
                        if section == "directories" {
                    
                            main_directory.push_str(value)

                        }

                    }
            
                    if variable == "other_directories" && section == "directories" {

                        let directories = variable.split(' ');
                
                        for directory in directories {

                            let directory = directory.to_string();
                            other_directories.push(directory);

                        }

                    }

                    if variable == "assigned_types" && section == "directories" {

                        let types = variable.split(' ');

                        for dtype in types {
                    
                            let dtype = dtype.to_string();
                            assigned_types.push(dtype)

                        }

                    }

                }

            }

        }

        Err(error) => {

            println!(
                
                "couldn't read config file: {}",
                error
            
            );
            return

        }

    }

    println!("{}, {:?}, {:?}", main_directory, other_directories, assigned_types)

}