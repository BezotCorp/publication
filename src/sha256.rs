use std::{fs::File, io::Read, path::Path};

use sha2::{Digest, Sha256};

pub(crate) fn is_valid(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(crate) fn fingerprint(path: &Path) -> Result<String, String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;

    if !metadata.file_type().is_file() {
        return Err(format!("Expected a regular file: {}", path.display()));
    }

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
        .collect())
}
