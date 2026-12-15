# Lindexer
<table>
  <tr>
    <td>
      <b>
        a CLI file by-type sorter/indexer (soon with online capabilities), written in Rust. Copyright (C) 2026 ghlilith1k.
        GNU/GPLv2 only.
      </b>
    </td>
    <td>
      <img src="assets/preview.png" width="2000">
    </td>
  </tr>
</table>

# Description

lindexer is a CLI utility for by-type file sorting/indexing, basically it gets the list of all files in a specific directory (the main directory where you put all files of every kind you want to sort) and lindexer sorts them in the corresponding directory based on the file type. it works using a sequential algorithm that detects file wildcards, assigns a certain directory to it, then moves the file in the assigned directory. in the future, lindexer will also support online file grabbing/indexing (basically giving lindexer a list of youtube/spotify or other platforms links and lindexer converts and downloads the videos/audio/files and sort/indexes them automatically but this part is still getting planned). note that this project is pretty big and it will take a lot of time to code, stay tuned for updates.
**bugs are expected, please report them in the "issues" tab**

# How to Install:

    make

# Usage:

    lindexer

# About

**note: lindexer has only been tested on GNU/linux, stability/full functionality and compilation on other OSes is not guaranteed.**

**some info might be inaccurate since the project is still in heavy shaping**

- current version: v0.0.3-alpha
- current stable: none
- total lines of code: 346
- for future releases: see "Dev Notes"

# Dev Notes / Known Issues

- finish parsing implementation
- work on sorting algorithm
- work on config arguments
- rework on logging
- implement an indexing algorithm based on config "*dir" extensions
- make the program lighter and shorter
- improve config parsing
- implement a more advanced sorting algorithm
- implement automatic directory maker/resolver
- extend config
- add logo
- add "features" tab in README.md
- clarify licensing
- in release v0.1.0-beta: sorting algorithm is broken
- use .toml for config
- add an option to modify config directly from lindexer
- add debug feature

# Changelog

## starting release: lindexer v0.0.1-alpha - packaged (23/11/2026)

just a starting point for future release

## release: lindexer v0.0.2-alpha - packaged (23/11/2026)

- implemented logging
- implemented input handling

## release: lindexer v0.0.3-alpha - packaged (29/11/2026)

- implemented basic sorting algorithm
- implemented fs calls
- reordered uses
- added example config
- added files fetching algorithm

## release: lindexer v0.1.0-beta - skipped

- heavily reshaped program structure
- verbosily commented the code
- improved config system
- improved indexing algorithm
- fixed licensing headers
- added logo
- enforced GNU/GPL version 2
- switched config directory from ~/.config/lindexer to ~/.lindexer

## mayor release: lindexer v0.1.1-beta - in development

- basically everything in release v0.1.0-beta but rewritten nicely and improved algorithms