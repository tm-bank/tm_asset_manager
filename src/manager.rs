use std::{fs, io, path::PathBuf};

use zip::ZipArchive;

pub fn validate_folder(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", path.display()));
    }
    if fs::read_dir(path).is_err() {
        return Err(format!("Cannot read directory: {}", path.display()));
    }
    Ok(())
}

pub fn reset_managed_dir(dir_name: &String, path: &PathBuf) -> Result<(), String> {
    let managed_path = path.join(dir_name);

    if managed_path.exists() {
        if let Err(e) = fs::remove_dir_all(&managed_path) {
            return Err(format!(
                "Failed to clear managed dir {}: {}",
                managed_path.display(),
                e
            ));
        }
    }

    if let Err(e) = fs::create_dir(managed_path) {
        return Err(format!(
            "Failed to create managed dir {} in {}: {}",
            dir_name,
            path.display(),
            e
        ));
    }

    Ok(())
}

pub fn extract_archive(archive_path: &PathBuf, out_path: &PathBuf) -> Result<PathBuf, String> {
    let file = fs::File::open(archive_path)
        .map_err(|e| format!("Failed to open archive '{}': {}", archive_path.display(), e))?;

    let mut archive = ZipArchive::new(file).map_err(|e| {
        format!(
            "Failed to read zip archive '{}': {}",
            archive_path.display(),
            e
        )
    })?;

    for i in 0..archive.len() {
        let mut file_in_archive = archive.by_index(i).map_err(|e| e.to_string())?;

        if file_in_archive.name().starts_with("__MACOSX")
            || file_in_archive.name().ends_with(".DS_Store")
        {
            continue;
        }

        let outpath = match file_in_archive.enclosed_name() {
            Some(path) => out_path.join(path),
            None => continue,
        };

        if file_in_archive.name().ends_with('/') {
            fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
            }

            let mut outfile = fs::File::create(&outpath).map_err(|e| e.to_string())?;
            io::copy(&mut file_in_archive, &mut outfile).map_err(|e| e.to_string())?;
        }
    }

    Ok(out_path.clone())
}
