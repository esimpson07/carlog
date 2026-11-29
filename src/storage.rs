use std::error::Error;
use std::fs;
use std::path::Path;

use crate::models::Data;

/// stores all data in the working directory
pub const DATA_FILE: &str = "maintenance.json";

/// loads from the filepath, returns Default if nonexistent
pub fn load(path: &Path) -> Result<Data, Box<dyn Error>> {
    // if the path doesn't exist, then return Default
    if !path.exists() {
        return Ok(Data::default());
    }

    // gets the text from the path and then converts it to data
    let text = fs::read_to_string(path)?;
    let data = serde_json::from_str(&text)?;
    Ok(data)
}

/// saves data to a specified filepath, creates if it does not exist
pub fn save(path: &Path, data: &Data) -> Result<(), Box<dyn Error>> {
    // creates the parent folder if it does not exist
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // converts the data to a string, then writes it to the filepath
    let text = serde_json::to_string_pretty(data)?;
    fs::write(path, text)?;
    Ok(())
}
