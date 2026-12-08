
use std::{error::Error, fs, path::PathBuf};

pub fn app_data_dir() -> Result<PathBuf, Box<dyn Error>> {
    let base = sysdirs::data_local_dir()
        .ok_or("Could not determine application data directory")?;
    let app_dir = base.join("money_gone_where");
    fs::create_dir_all(&app_dir)?;
    println!("Application data directory: {:?}", app_dir);
    Ok(app_dir)
}
