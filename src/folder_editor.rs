use crate::config::{load_config, new_config, save_config, Save};
use crate::tools::mokuro_write;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::OsStr;
use std::fs::exists;
use std::path::Path;
use uuid::Uuid;
#[derive(Serialize, Deserialize)]
pub struct Data {
    pub version: String,
    pub title: String,
    pub title_uuid: Uuid,
    pub volume: String,
    pub volume_uuid: Uuid,
    pub pages: Vec<Value>,
}
pub fn mokuro_folder_edit(path: String, custom_name: Option<&String>) {
    let extension_check = Path::new(&path)
        .extension()
        .and_then(OsStr::to_str)
        .unwrap();
    let config_file = "./config.json";
    match extension_check {
        "mokuro" => {
            match custom_name {
                None => {
                    let config_check = exists(&config_file).unwrap();
                    match config_check {
                        true => {
                            let save_files: Save = load_config(&config_file.to_string()).unwrap();
                            let saved_title: String = save_files.title;
                            let saved_title_uuid: Uuid = save_files.title_uuid;
                            print!("[saved config] ");
                            mokuro_write(&path, saved_title, saved_title_uuid);
                        }
                        false => new_config(config_file.to_string()),
                    }
                }
                Some(name) => {
                    let title_uuid: Uuid = Uuid::new_v4();
                    mokuro_write(&path.to_string(), name.to_string(), title_uuid);
                    save_config(name.to_string(), title_uuid, config_file.to_string());
                }
            };
        }
        _ => println!(
            "[non mokuro] {} : Not mokuro files. Refused to elaborate further",
            &path
        ),
    }
}
