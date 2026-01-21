// mokuro folder name changer - version 0.0.3
// create by nafandi, warning : retarded code, since I still new at rust
// 0.0.2 : more slient program than before
// 0.0.3 : rename some function names to improve readability
// 0.0.4 : separate code to improve readability
mod config;
mod folder_editor;
mod tools;
use crate::folder_editor::mokuro_folder_edit;
use std::env;
// wrapper to mokuro_folder_edit
fn main() {
    let input: Vec<String> = env::args().collect();
    let check: Option<&String> = input.get(1);
    match check {
        None => {
            println!("Mokuro folder renamer - 0.0.4");
            println!("usage: MokuroTitleEditor (custom name) (name file.mokuro)");
        }
        Some(check) => {
            let custom_name: Option<&String> = input.get(2);
            match custom_name {
                None => mokuro_folder_edit(check.to_string(), None),
                Some(second_check) => mokuro_folder_edit(second_check.to_string(), Some(&check)),
            }
        }
    }
}
