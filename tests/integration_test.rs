[cfg(test)]
mod tests {
	use super::*;
	use std::fs;
	use std::path::Path;

	#[test]
	fn test_file_comparison() {
		let file1_content = r#"{\"key\": \"value1\"}"#;
		let file2_content = r#"{\"key\": \"value2\"}"#;

		fs::write("test_file1.json", file1_content).expect("Unable to write file");
		fs::write("test_file2.json", file2_content).expect("Unable to write file");

		let result = compare_files("test_file1.json", "test_file2.json");

		assert!(result.is_some());
		assert_eq!(result.unwrap(), true);
	}
}
