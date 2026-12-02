use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

pub(crate) struct Artifact {
    path: PathBuf,
    name: String,
    digest: String,
}

impl Artifact {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn digest(&self) -> &str {
        &self.digest
    }

    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;

        if !metadata.file_type().is_file() {
            return Err(format!(
                "Artifact is not a regular file: {}",
                path.display()
            ));
        }

        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Invalid artifact name")?
            .to_owned();

        if name.starts_with('-')
            || name.contains('#')
            || name.contains('\\')
            || name.chars().any(char::is_control)
        {
            return Err(format!("Invalid artifact name: {name}"));
        }

        Ok(Self {
            path: path.canonicalize().map_err(|error| error.to_string())?,
            name,
            digest: Self::fingerprint(path)?,
        })
    }

    pub(crate) fn fingerprint(path: &Path) -> Result<String, String> {
        let mut file = File::open(path).map_err(|error| error.to_string())?;

        let mut digest = Sha256::new();
        let mut buffer = [0_u8; 65536];

        loop {
            let count = file.read(&mut buffer).map_err(|error| error.to_string())?;

            if count == 0 {
                break;
            }

            digest.update(&buffer[..count]);
        }

        Ok(digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>())
    }

    pub(crate) fn verify(&self) -> Result<(), String> {
        if Self::fingerprint(&self.path)? != self.digest {
            return Err(format!(
                "Artifact changed during publication: {}",
                self.name
            ));
        }

        Ok(())
    }
}
