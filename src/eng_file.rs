use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write},
    path::PathBuf,
};

use crate::eng_struct::EngStruct;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EngFileType {
    #[default]
    Unknown,
    JSON,
    TOML,
    YAML,
}

#[derive(Debug, Default)]
pub struct EngFile {
    file_path: PathBuf,
    file_type: EngFileType,
}

impl EngFile {
    pub fn new(file_path: &PathBuf) -> Self {
        Self {
            file_path: file_path.to_owned(),
            file_type: Self::check_file_type(file_path),
        }
    }

    pub fn check_file_type(file_path: &PathBuf) -> EngFileType {
        if file_path.is_empty() || file_path.is_dir() {
            return EngFileType::Unknown;
        }
        let file_ext = file_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());

        match file_ext.as_deref() {
            Some("json") => EngFileType::JSON,
            Some("toml") => EngFileType::TOML,
            Some("yaml") | Some("yml") => EngFileType::YAML,
            Some(_) | _ => EngFileType::Unknown,
        }
    }

    pub fn set_file_type(&mut self, file_type: EngFileType) {
        self.file_type = file_type;
    }

    pub fn file_type(&self) -> EngFileType {
        self.file_type
    }

    pub fn read(&self) -> Result<EngStruct, Box<dyn Error>> {
        match self.file_type {
            EngFileType::JSON => {
                let file_contents = fs::read_to_string(&self.file_path)?;
                Ok(serde_json::from_str(&file_contents)?)
            }
            EngFileType::TOML => {
                let file_contents = fs::read_to_string(&self.file_path)?;
                Ok(toml::from_str(&file_contents)?)
            }
            EngFileType::YAML => {
                let file_contents = fs::read_to_string(&self.file_path)?;
                Ok(serde_saphyr::from_str(&file_contents)?)
            }
            EngFileType::Unknown => Err(Box::new(io::Error::new(
                ErrorKind::InvalidFilename,
                "Invalid file name",
            ))),
        }
    }

    pub fn create(&self, data: &EngStruct) -> Result<(), Box<dyn Error>> {
        match self.file_type {
            EngFileType::JSON => Ok(OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.file_path)?
                .write_all(serde_json::to_string_pretty(data)?.as_bytes())?),
            EngFileType::TOML => Ok(OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.file_path)?
                .write_all(toml::to_string_pretty(data)?.as_bytes())?),
            EngFileType::YAML => Ok(OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.file_path)?
                .write_all(serde_saphyr::to_string(data)?.as_bytes())?),
            EngFileType::Unknown => Err(Box::new(io::Error::new(
                ErrorKind::InvalidFilename,
                "Invalid file name",
            ))),
        }
    }

    pub fn update(&self, data: &EngStruct) -> Result<(), Box<dyn Error>> {
        match self.file_type {
            EngFileType::JSON => Ok(OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.file_path)?
                .write_all(serde_json::to_string_pretty(data)?.as_bytes())?),
            EngFileType::TOML => Ok(OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.file_path)?
                .write_all(toml::to_string_pretty(data)?.as_bytes())?),
            EngFileType::YAML => Ok(OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.file_path)?
                .write_all(serde_saphyr::to_string(data)?.as_bytes())?),
            EngFileType::Unknown => Err(Box::new(io::Error::new(
                ErrorKind::InvalidFilename,
                "Invalid file name",
            ))),
        }
    }
}
