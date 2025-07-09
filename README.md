# auto-config-diff-validator

Automated configuration file difference validator. Validates differences between configuration files across environments to prevent drift and ensure consistency.

## Installation

To install the dependencies, run:

	cargo build

## Usage

To compare configuration files, run:

	cargo run -- --file1 path/to/file1 --file2 path/to/file2
