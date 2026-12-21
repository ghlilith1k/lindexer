/* 
 
 configparser.rs - v0.2.0-beta (testing only, not finished)

 SPDX-License-Identifier: GPL-2.0-only

*/

/* dependencies */
use std::{
    fs,
    env,
    fs::File,
    path::Path
};

/* config struct */
pub struct Config {

}

/* config system implementations */
impl Config {
    
    /* config creator */
    pub fn create(config_directory_path: &str, config_file_path: &str, config_file_strings: &str) {

        /* home directory path constructing */
        let home_directory = env::var_os("HOME").expect("HOME not set");
        let home_directory = home_directory.to_str().unwrap();
        let home_directory= home_directory.trim().to_string();
        
        /* config directory path constructing */
        let config_directory_path = home_directory.clone() + config_directory_path;

        /* config file path constructing */
        let config_file_path = config_directory_path.clone() + config_file_path;
        let config_file_path = config_file_path.trim();
        
        /* config directory maker */

        /* checks if config directory exists */
        if !Path::new(&config_directory_path).is_dir() {
            
            /* creates config directory */
            match fs::create_dir(config_directory_path) {

                /* prints message if it succeeds  */
                Ok(_) => {

                    println!("config directory created successfully!")

                }

                /* prints message if it fails */
                Err(error) => {

                    println!("couldn't create config file: {error}");
                    return

                }

            }

        }

        /* config file maker */

        /* checks if config file exists*/
        if !Path::new(config_file_path).is_file() {

            /* creates config file */
            match File::create(config_file_path) {

                /* prints message if it succeeds */
                Ok(_) => {

                    println!("config file created successfully!")

                }

                /* prints error if it fails */
                Err(error) => {

                    println!("couldn't create config file: {error}");
                    return

                }

            }

        }

        /* checks if config file is empty */
        if fs::read_to_string(config_file_path).expect("failed to read file").is_empty() {

            /* proceed with config file example writing if config file is empty */
            println!("config file is empty, writing example config to config file")
            
        } else {

            /* exit early if config file is not empty */
            return

        }

        /* writes example config to config file */
        match fs::write(config_file_path, config_file_strings) {

            /* prints message if it succeeds  */
            Ok(_) => {

                println!("example config wrote to config file successfully!");
                return

            }

            /* prints error if it fails */
            Err(error) => {

                println!("couldn't write example config to config file: {error}");
                return

            }

        }

    }

    /* config parser */
    pub fn parse(config_directory_path: &str, config_file_path: &str) {

        /* home directory path constructing */
        let home_directory = env::var_os("HOME").expect("HOME not set");
        let home_directory = home_directory.to_str().unwrap();
        let home_directory = home_directory.trim().to_string();        

        /* config directory path constructing */
        let config_directory_path = home_directory + config_directory_path;

        /* config file path constructing */
        let config_file_path = config_directory_path + config_file_path;
        let config_file_path = config_file_path.trim();
        
        /* config file contents initalization */
        let mut config_file_contents = String::new();

        /* Config struct variables constructing */
        let main_directory = String::new();
        let other_directories: Vec<String> = Vec::new();
        let assigned_types: Vec<String> = Vec::new();

        /* config file parsing algorithm */
        
        /* read config file contents */
        match fs::read_to_string(config_file_path) {

            /* pushes config file contents to external variable if it succeeds */
            Ok(contents) => {

                config_file_contents.push_str(&contents);

            }

            /* prints error if it fails */
            Err(error) => {

                println!("couldn't read config file contents: {error}")

            }

        }

        /* divides sections */
        for line in config_file_contents.lines() {

            println!("{line}")

        }

    }

}

/* EOF */