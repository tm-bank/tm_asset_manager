use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use zip::ZipArchive;

pub fn validate_directory(path: &PathBuf) -> Result<(), String> {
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
    let file_for_analysis = fs::File::open(archive_path)
        .map_err(|e| format!("Failed to open archive '{}': {}", archive_path.display(), e))?;

    let archive_for_analysis = ZipArchive::new(file_for_analysis).map_err(|e| {
        format!(
            "Failed to read zip archive '{}': {}",
            archive_path.display(),
            e
        )
    })?;

    let root_items: HashSet<_> = archive_for_analysis
        .file_names()
        .filter_map(|name| Path::new(name).components().next())
        .map(|comp| comp.as_os_str().to_owned())
        .collect();

    let final_out_path = if root_items.len() > 1 {
        let archive_name = archive_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("archive_contents");
        out_path.join(archive_name)
    } else {
        out_path.clone()
    };

    fs::create_dir_all(&final_out_path).map_err(|e| {
        format!(
            "Failed to create output directory '{}': {}",
            final_out_path.display(),
            e
        )
    })?;

    let file_for_extraction = fs::File::open(archive_path).map_err(|e| {
        format!(
            "Failed to re-open archive for extraction '{}': {}",
            archive_path.display(),
            e
        )
    })?;

    let mut archive = ZipArchive::new(file_for_extraction).map_err(|e| {
        format!(
            "Failed to read zip archive '{}': {}",
            archive_path.display(),
            e
        )
    })?;

    for i in 0..archive.len() {
        let mut file_in_archive = archive.by_index(i).map_err(|e| e.to_string())?;

        let outpath = match file_in_archive.enclosed_name() {
            Some(path) => final_out_path.join(path),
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

    Ok(final_out_path)
}

#[macro_export]
macro_rules! validate_directory {
    ($dir_path:expr) => {
        if let Err(e) = manager::validate_directory($dir_path) {
            cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
            exit(1);
        }
    };
}

#[macro_export]
macro_rules! validate_directories {
    ($( $x:expr ),*) => {
        $(
            validate_directory!($x);
        )*
    };
}

#[macro_export]
macro_rules! reset_directories {
    ($subdir_name:expr, $( $x:expr ),*) => {
        $(
            if let Err(e) = manager::reset_managed_dir($subdir_name, $x) {
                cli::log_header("ERR", &e, 0, Some(cli::CLI_RED_HEADER));
                exit(1);
            }
        )*
    };
}
