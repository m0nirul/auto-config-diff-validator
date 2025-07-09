use clap::Parser;
use std::fs;
use std::path::Path;
use diff::files::FileDiff;
use serde_json::Value;

#[derive(Parser, Debug)]
#[command(name = "auto-config-diff-validator", about = "Validates differences between configuration files")]
struct Args {
	#[arg(short, long)]
	file1: String,
	#[arg(short, long)]
	file2: String,
}

fn main() {
	let args = Args::parse();

	let file1_content = fs::read_to_string(Path::new(&args.file1)).expect("Unable to read file");
	let file2_content = fs::read_to_string(Path::new(&args.file2)).expect("Unable to read file");

	let file1_json: Value = serde_json::from_str(&file1_content).expect("JSON was not well-formatted");
	let file2_json: Value = serde_json::from_str(&file2_content).expect("JSON was not well-formatted");

	let diff = FileDiff::new(
		&file1_content,
		&file2_content,
	).expect("Unable to create file diff");

	println!("Diff between {} and {}:", args.file1, args.file2);
	println!("{:#?}", diff);
}
