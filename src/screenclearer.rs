/* 
 
 screenclearer.rs - v0.2.0-beta

 SPDX-License-Identifier: GPL-2.0-only

*/

/* dependencies */
use clearscreen::clear;

/* screen cleaning flux */
pub fn screen_clear() {

    /* clears screen */
    match clear() {

        /* do nothing if it succeeds */
        Ok(_) => {}
        
        /* prints error if it fails */
        Err(error) => {

            println!("couldn't clear screen: {error}")

        }

    }

}

/* EOF */