//! The store a program runs against: every library here, every
//! X_eTaL-FBP library and every X_eTaL-libraries library as `Name.xtl` (and `Name.xtlm`), files the
//! program writes kept in memory, pictures it shows collected.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use xetal_store::Store;

use crate::{LIBRARIES, UPSTREAM};

#[derive(Default)]
pub struct Memory {
    files: Mutex<HashMap<String, String>>,
    shown: Mutex<Vec<String>>,
}

impl Memory {
    /// A store holding every library: X_eTaL-libraries' and
    /// X_eTaL-FBP's first, so a library here wins a clash of names (as
    /// on XETAL_PATH).
    pub fn with_libraries() -> Self {
        let mut files: HashMap<String, String> = HashMap::new();
        for (path, text) in UPSTREAM {
            files.insert(path.to_string(), text.to_string());
        }
        for l in LIBRARIES {
            if !l.source.is_empty() {
                files.insert(format!("{}.xtl", l.name), l.source.to_string());
            }
            if !l.macros.is_empty() {
                files.insert(format!("{}.xtlm", l.name), l.macros.to_string());
            }
        }
        Memory { files: Mutex::new(files), ..Memory::default() }
    }
}

impl Store for Memory {
    fn get(&self, path: &str) -> Result<String, String> {
        let files = self.files.lock().map_err(|e| e.to_string())?;
        files.get(path).cloned().ok_or_else(|| format!("{path}: no such file"))
    }

    fn put(&self, path: &str, text: &str) -> Result<(), String> {
        let mut files = self.files.lock().map_err(|e| e.to_string())?;
        files.insert(path.to_string(), text.to_string());
        Ok(())
    }

    fn line(&self) -> Result<String, String> {
        Err("the live demo has no keyboard input".into())
    }

    fn show(&self, svg: &str) -> Result<(), String> {
        self.shown.lock().map_err(|e| e.to_string())?.push(svg.to_string());
        Ok(())
    }

    fn take_shown(&self) -> Vec<String> {
        self.shown.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default()
    }
}

/// Install the libraries' store for every run from now on.
pub fn install() {
    xetal_store::install(Arc::new(Memory::with_libraries()));
}
