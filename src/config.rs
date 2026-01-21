use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::write;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::path::Path;
use uuid::Uuid;
#[derive(Serialize, Deserialize)]
pub struct Save {
    pub title: String,
    pub title_uuid: Uuid,
}
// config related
pub fn save_config(new_title: String, new_title_uuid: Uuid, config_file: String) {
    let edit: Save = Save {
        title: new_title,
        title_uuid: new_title_uuid,
    };
    let save_config = serde_json::to_string(&edit);
    let saving = write(config_file, save_config.unwrap());
    match saving {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    }
}
pub fn new_config(config_file: String) {
    println!("[new config] input your new folder title :");
    let mut title = String::new();
    let _ = io::stdin().read_line(&mut title);
    let title_uuid: Uuid = Uuid::new_v4();
    save_config(title.trim().to_string(), title_uuid, config_file);
}
pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Save, Box<dyn Error>> {
    // unimportant todo : proper error handling instead of panic
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let save_data: Save = serde_json::from_reader(reader)?;
    Ok(save_data)
}
