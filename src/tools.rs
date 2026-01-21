use crate::folder_editor::Data;
use std::error::Error;
use std::fs::write;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use uuid::Uuid;
// file loading function
fn mokuro_read<P: AsRef<Path>>(path: P) -> Result<Data, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mokuro_data: Data = serde_json::from_reader(reader)?;
    Ok(mokuro_data)
}
fn mokuro_info(value: &Data) {
    println!(
        "{} : Folder name changed to {} with UUID {}",
        value.volume, value.title, value.title_uuid
    );
}

// function that modify files
pub fn mokuro_write(path: &String, new_title: String, new_title_uuid: Uuid) {
    let mokuro_data: Data = mokuro_read(&path).unwrap();
    let edit = Data {
        title: new_title,
        title_uuid: new_title_uuid,
        ..mokuro_data
    };
    mokuro_info(&edit);
    let save_file = serde_json::to_string(&edit).unwrap();
    let saving = write(path, save_file);
    match saving {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    }
}
