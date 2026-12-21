/* 
 
 configparser.rs - v0.2.0-beta

 SPDX-License-Identifier: GPL-2.0-only

*/

/* dependencies */
use std::{
    fs,
    fs::File,
    env,
    path::{
        Path
    }
};

/* embedded strings */
const CONFIG_DIRECTORY_PATH: &str = "/.lindexer";
const CONFIG_FILE_PATH: &str = "/lindexer.toml";
const CONFIG_FILE_CONTENTS: &str = include_str!("lindexer.toml");

pub struct Config {

    main_directory: String,
    other_directories: Vec<String>,
    assigned_types: Vec<String>

}

/* execution flux */
pub fn config_parser() -> Config {  
    
    /* 
        checks if both config directory and config file exists,
        if they don't, then creates them.
    */
    let main_directory = String::new();
    let other_directories: Vec<String> = Vec::new();
    let assigned_types: Vec<String> = Vec::new();
    let user_home_directory = env::var_os("HOME").expect("HOME not set").to_str().unwrap().to_string();
    let config_directory_path = format!("{}{}", user_home_directory, CONFIG_DIRECTORY_PATH);
    let config_file_path = format!("{}{}", config_directory_path, CONFIG_FILE_PATH);
    println!("{} {} {}", user_home_directory, config_directory_path, config_file_path);
    loop {
        
        match Path::new(&config_directory_path).is_dir() {

            true => {

                match File::create(&config_file_path) {

                    Ok(_) => {

                        println!("config file successfully created at {}\r\n", config_file_path);
                        break

                    }

                    Err(error) => {

                        println!("couldn't create config file at {}: {}\r\n", config_file_path, error);
                        break

                    }

                }

            }

            false => {

                match fs::create_dir(&config_directory_path) {

                    Ok(_) => {

                        println!("config directory successfully created at {}\r\n", config_directory_path)

                    }

                    Err(error) => {

                        println!("couldn't create config file at {}: {}\r\n", config_directory_path, error);
                        break

                    }

                }

            }

        }

    }

}