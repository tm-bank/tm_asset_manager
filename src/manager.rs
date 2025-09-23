use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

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

    let mut top_level_dirs = HashSet::new();
    for i in 0..archive.len() {
        let file = archive.by_index(i).unwrap();
        if file.name().starts_with("__MACOSX") || file.name().ends_with(".DS_Store") {
            continue;
        }
        if let Some(first_comp) = Path::new(file.name()).components().next() {
            if let std::path::Component::Normal(comp_os_str) = first_comp {
                top_level_dirs.insert(comp_os_str.to_string_lossy().into_owned());
            }
        }
    }

    if top_level_dirs.len() != 1 {
        return Err(format!(
            "Archive must contain exactly one root folder, but found {}: {:?}",
            top_level_dirs.len(),
            top_level_dirs
        ));
    }
    let root_folder_name = top_level_dirs.into_iter().next().unwrap();

    for i in 0..archive.len() {
        let mut file_in_archive = archive.by_index(i).map_err(|e| e.to_string())?;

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

    let final_path = out_path.join(&root_folder_name);
    Ok(final_path)
}
