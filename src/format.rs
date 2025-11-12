use super::request::Request;
use serde_json;
use serde_yaml::to_string as to_yaml;
use toml::to_string as to_toml;
use std::fs::File;
use std::io::Read;

pub fn run() {
    let mut file = File::open("request.json").unwrap();
    let mut json_str = String::new();
    file.read_to_string(&mut json_str).unwrap();

    let request: Request = serde_json::from_str(&json_str).unwrap();

    let yaml_str = to_yaml(&request).unwrap();
    println!("YAML:\n{}", yaml_str);

    let toml_str = to_toml(&request).unwrap();
    println!("TOML:\n{}", toml_str);
}
