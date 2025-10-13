use std::fs;
use std::path::Path;
use serde_json::Value;
use std::collections::HashMap;

pub fn compare_configs(file1: &str, file2: &str) -> Result<HashMap<String, (Value, Value)>, String> {
    let file1_content = fs::read_to_string(Path::new(file1));
    let file2_content = fs::read_to_string(Path::new(file2));
    
    let file1_json: Value = serde_json::from_str(&file1_content).map_err(|e| e.to_string())?;
    let file2_json: Value = serde_json::from_str(&file2_content).map_err(|e| e.to_string())?;
    
    let mut differences = HashMap::new();
    compare_json(&file1_json, &file2_json, &mut differences);
    
    Ok(differences)
}

fn compare_json(json1: &Value, json2: &Value, differences: &mut HashMap<String, (Value, Value)>) {
    match (json1, json2) {
        (Value::Object(obj1), Value::Object(obj2)) => {
            for key in obj1.keys() {
                if !obj2.contains_key(key) {
                    differences.insert(key.clone(), (obj1[key].clone(), Value::Null));
                }
            }
            for key in obj2.keys() {
                if !obj1.contains_key(key) {
                    differences.insert(key.clone(), (Value::Null, obj2[key].clone()));
                }
            }
            for key in obj1.keys() {
                if obj2.contains_key(key) {
                    compare_json(&obj1[key], &obj2[key], differences);
                }
            }
        }
        (Value::Array(arr1), Value::Array(arr2)) => {
            let len = arr1.len().min(arr2.len());
            for i in 0..len {
                compare_json(&arr1[i], &arr2[i], differences);
            }
            if arr1.len() > arr2.len() {
                for i in len..arr1.len() {
                    differences.insert(i.to_string(), (arr1[i].clone(), Value::Null));
                }
            } else if arr2.len() > arr1.len() {
                for i in len..arr2.len() {
                    differences.insert(i.to_string(), (Value::Null, arr2[i].clone()));
                }
            }
        }
        (val1, val2) => {
            if val1 != val2 {
                differences.insert("root".to_string(), (val1.clone(), val2.clone()));
            }
        }
    }
}
