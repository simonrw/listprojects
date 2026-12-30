# Project Activation Specification

## Purpose

Defines how a selected project is opened in the user's terminal multiplexer.

## Requirements

### Requirement: Activation is delegated to tnew
The system SHALL activate a project by replacing itself with `tnew`, passing the project path as the only argument. `tnew` owns multiplexer selection, session naming, reuse and creation.

#### Scenario: Project selected
- **WHEN** the user selects the project at `/Users/simon/dev/dotfiles`
- **THEN** the system runs `tnew /Users/simon/dev/dotfiles`

#### Scenario: tnew is not installed
- **WHEN** `tnew` is not on `PATH`
- **THEN** the system exits with an error that names `tnew`

### Requirement: Consistent activation entry points
The system SHALL activate a project the same way after interactive project selection and after project selection through `--path`.

#### Scenario: Interactive selection
- **WHEN** the user selects a project in the interactive finder
- **THEN** the system activates it according to the project activation requirements

#### Scenario: Path shortcut
- **WHEN** the user supplies a valid project through `--path`
- **THEN** the system activates it according to the same project activation requirements
