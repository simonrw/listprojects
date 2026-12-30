# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/simonrw/listprojects/compare/v0.1.16...v0.2.0) - 2026-12-30

### Added

- [**breaking**] open projects with [tnew](https://github.com/simonrw/dotfiles/blob/main/.bin/tnew)

## [0.1.16](https://github.com/simonrw/listprojects/compare/v0.1.15...v0.1.16) - 2026-10-08

### Fixed

- activate Rex projects with tmux-style session names ([#23](https://github.com/simonrw/listprojects/pull/23))

## [0.1.15](https://github.com/simonrw/listprojects/compare/v0.1.14...v0.1.15) - 2026-10-08

### Added

- support rex backend ([#21](https://github.com/simonrw/listprojects/pull/21))

## [0.1.14](https://github.com/simonrw/listprojects/compare/v0.1.13...v0.1.14) - 2026-09-29

### Added

- handle session backends  and their different names

## [0.1.13](https://github.com/simonrw/listprojects/compare/v0.1.12...v0.1.13) - 2026-09-16

### Added

- support SESSION_BACKEND envar

## [0.1.12](https://github.com/simonrw/listprojects/compare/v0.1.11...v0.1.12) - 2026-08-20

### Added

- identify git worktrees by repository ([#17](https://github.com/simonrw/listprojects/pull/17))

## [0.1.11](https://github.com/simonrw/listprojects/compare/v0.1.10...v0.1.11) - 2026-08-10

### Added

- add Herdr workspace support ([#16](https://github.com/simonrw/listprojects/pull/16))

### Other

- init

## [0.1.10](https://github.com/simonrw/listprojects/compare/v0.1.9...v0.1.10) - 2026-08-04

### Added

- support dots in session names

### Other

- Fix release workflow

## [0.1.9](https://github.com/simonrw/listprojects/compare/v0.1.8...v0.1.9) - 2026-08-03

### Added

- support pure jj projects
- format

### Fixed

- release config for version detecting
- default to dark mode

### Other

- add more cases to compute_session_name tests
- use release token for releases
- release v0.1.8 ([#11](https://github.com/simonrw/listprojects/pull/11))

## [0.1.8](https://github.com/simonrw/listprojects/releases/tag/v0.1.8) - 2026-03-18

### Fixed

- *(session)* check tmux status when creating session

### Other

- Bump for version 0.1.8 ([#10](https://github.com/simonrw/listprojects/pull/10))
- Add release building to workflow
- release v0.1.6 ([#7](https://github.com/simonrw/listprojects/pull/7))
- bump version ([#9](https://github.com/simonrw/listprojects/pull/9))
- Update release-plz workflow configuration
- Add frecency-based sorting for project selection ([#8](https://github.com/simonrw/listprojects/pull/8))
- Bump for v0.1.6
- Integrate release binary builds into release-plz workflow ([#6](https://github.com/simonrw/listprojects/pull/6))
- release v0.1.5 ([#5](https://github.com/simonrw/listprojects/pull/5))
- Support direct path switching via --path flag ([#4](https://github.com/simonrw/listprojects/pull/4))
- release v0.1.4 ([#3](https://github.com/simonrw/listprojects/pull/3))
- Disable crates.io publishing in release-plz
- Add release-plz integration
- Bump version
- Switch spawn for status
- package update
- Bump version
- Implement --list mode
- Add claude.md
- Add --clear flag to clear the cache
- Bump version
- Only emit new item if not already cached
- Implement disk caching
- Update edition to 2024
- update package versions
- Fix clippy lint
- Include version flag
- Detect system colour theme
- Add mise config
- Set up rust flake
- Fix session name
- Speed up searching
- Implement tmux integration
- Fresh start
- Use tagged version of dependency
- Use my fork of skim
- Update packages
- Pick up skim colour from environment
- Replicate my default settings
- Support performant release builds
- Do not select if abort
- Rename binary
- Remove old Go code
- Finish last few tmux methods
- Fix bug with project list
- Remove debug statement
- Use correct cache syntax
- Start to set up tmux wrapper
- Set up basic working example
- Add rust project
- Handle session already existing
- Update dependencies
- Correct pre-commit hook
- Correct ability to use attach-client
- Correct attach-session arguments
- Extract runTmuxCommand function
- Extract tmux package
- Handle error running tmux
- Save cache on ctrl-c
- Exit with 1 status code on ctrl-c
- Handle ctrl-c
- Implement tmux commands
- Allow prefix and session name configuration
- Read in config file
- Reinstates previous functionality
- Adds golang pre-commit
- Start to set up tmux abstraction
- Add header
- Rename project
- Adds clear option
- Set up go project
- Remove old rust version
- Switch to 2021 edition
- Support custom prefix for directories
- Allow for deeper directory trees
- Only propose paths if they are git directories
- Use environment variable for filtering
- Attach session when not in tmux
- Downgrade two log entries
- Fixes clippy lints
- Refactor out create_builder function
- Adds colour options
- Revert "Shows preview"
- Shows preview
- Supports multiple directories and custom depths
- Use config dir for macos
- Create session if absent
- Do not select on ctrl-c
- Supports config file
- Use full height
- Supports selecting a project
- Supports selecting a session
- Adds toml
- Play with skim and channels
- Adds options parsing
- Includes skim library
- Creates rust project
- Initial commit

## [0.1.7](https://github.com/simonrw/listprojects/releases/tag/v0.1.7) - 2026-03-18

### Fixed

- *(session)* check tmux status when creating session

### Other

- bump version ([#9](https://github.com/simonrw/listprojects/pull/9))
- Update release-plz workflow configuration
- Add frecency-based sorting for project selection ([#8](https://github.com/simonrw/listprojects/pull/8))
- Bump for v0.1.6
- Integrate release binary builds into release-plz workflow ([#6](https://github.com/simonrw/listprojects/pull/6))
- release v0.1.5 ([#5](https://github.com/simonrw/listprojects/pull/5))
- Support direct path switching via --path flag ([#4](https://github.com/simonrw/listprojects/pull/4))
- release v0.1.4 ([#3](https://github.com/simonrw/listprojects/pull/3))
- Disable crates.io publishing in release-plz
- Add release-plz integration
- Bump version
- Switch spawn for status
- package update
- Bump version
- Implement --list mode
- Add claude.md
- Add --clear flag to clear the cache
- Bump version
- Only emit new item if not already cached
- Implement disk caching
- Update edition to 2024
- update package versions
- Fix clippy lint
- Include version flag
- Detect system colour theme
- Add mise config
- Set up rust flake
- Fix session name
- Speed up searching
- Implement tmux integration
- Fresh start
- Use tagged version of dependency
- Use my fork of skim
- Update packages
- Pick up skim colour from environment
- Replicate my default settings
- Support performant release builds
- Do not select if abort
- Rename binary
- Remove old Go code
- Finish last few tmux methods
- Fix bug with project list
- Remove debug statement
- Use correct cache syntax
- Start to set up tmux wrapper
- Set up basic working example
- Add rust project
- Handle session already existing
- Update dependencies
- Correct pre-commit hook
- Correct ability to use attach-client
- Correct attach-session arguments
- Extract runTmuxCommand function
- Extract tmux package
- Handle error running tmux
- Save cache on ctrl-c
- Exit with 1 status code on ctrl-c
- Handle ctrl-c
- Implement tmux commands
- Allow prefix and session name configuration
- Read in config file
- Reinstates previous functionality
- Adds golang pre-commit
- Start to set up tmux abstraction
- Add header
- Rename project
- Adds clear option
- Set up go project
- Remove old rust version
- Switch to 2021 edition
- Support custom prefix for directories
- Allow for deeper directory trees
- Only propose paths if they are git directories
- Use environment variable for filtering
- Attach session when not in tmux
- Downgrade two log entries
- Fixes clippy lints
- Refactor out create_builder function
- Adds colour options
- Revert "Shows preview"
- Shows preview
- Supports multiple directories and custom depths
- Use config dir for macos
- Create session if absent
- Do not select on ctrl-c
- Supports config file
- Use full height
- Supports selecting a project
- Supports selecting a session
- Adds toml
- Play with skim and channels
- Adds options parsing
- Includes skim library
- Creates rust project
- Initial commit

## [0.1.5](https://github.com/simonrw/listprojects/releases/tag/v0.1.5) - 2026-03-17

### Fixed

- *(session)* check tmux status when creating session

### Other

- Support direct path switching via --path flag ([#4](https://github.com/simonrw/listprojects/pull/4))
- release v0.1.4 ([#3](https://github.com/simonrw/listprojects/pull/3))
- Disable crates.io publishing in release-plz
- Add release-plz integration
- Bump version
- Switch spawn for status
- package update
- Bump version
- Implement --list mode
- Add claude.md
- Add --clear flag to clear the cache
- Bump version
- Only emit new item if not already cached
- Implement disk caching
- Update edition to 2024
- update package versions
- Fix clippy lint
- Include version flag
- Detect system colour theme
- Add mise config
- Set up rust flake
- Fix session name
- Speed up searching
- Implement tmux integration
- Fresh start
- Use tagged version of dependency
- Use my fork of skim
- Update packages
- Pick up skim colour from environment
- Replicate my default settings
- Support performant release builds
- Do not select if abort
- Rename binary
- Remove old Go code
- Finish last few tmux methods
- Fix bug with project list
- Remove debug statement
- Use correct cache syntax
- Start to set up tmux wrapper
- Set up basic working example
- Add rust project
- Handle session already existing
- Update dependencies
- Correct pre-commit hook
- Correct ability to use attach-client
- Correct attach-session arguments
- Extract runTmuxCommand function
- Extract tmux package
- Handle error running tmux
- Save cache on ctrl-c
- Exit with 1 status code on ctrl-c
- Handle ctrl-c
- Implement tmux commands
- Allow prefix and session name configuration
- Read in config file
- Reinstates previous functionality
- Adds golang pre-commit
- Start to set up tmux abstraction
- Add header
- Rename project
- Adds clear option
- Set up go project
- Remove old rust version
- Switch to 2021 edition
- Support custom prefix for directories
- Allow for deeper directory trees
- Only propose paths if they are git directories
- Use environment variable for filtering
- Attach session when not in tmux
- Downgrade two log entries
- Fixes clippy lints
- Refactor out create_builder function
- Adds colour options
- Revert "Shows preview"
- Shows preview
- Supports multiple directories and custom depths
- Use config dir for macos
- Create session if absent
- Do not select on ctrl-c
- Supports config file
- Use full height
- Supports selecting a project
- Supports selecting a session
- Adds toml
- Play with skim and channels
- Adds options parsing
- Includes skim library
- Creates rust project
- Initial commit

## [0.1.4](https://github.com/simonrw/listprojects/releases/tag/v0.1.4) - 2026-03-09

### Fixed

- *(session)* check tmux status when creating session
