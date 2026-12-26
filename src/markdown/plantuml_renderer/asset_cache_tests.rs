use super::*;

#[test]
fn install_temp_file_handles_success_and_existing_invalid_destination() -> Result<(), String> {
    let root = temp_root("install");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let temporary = root.join("success.tmp");
    let destination = root.join("success.jar");
    std::fs::write(&temporary, b"installed").map_err(|error| error.to_string())?;
    PlantUmlJarAssetOps::install_temp_file(&temporary, &destination)?;
    assert_eq!(
        std::fs::read(&destination).map_err(|error| error.to_string())?,
        b"installed"
    );
    let temporary = root.join("race.tmp");
    let destination = root.join("race.jar");
    std::fs::write(&temporary, b"temporary").map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&destination).map_err(|error| error.to_string())?;
    let error = error_message(PlantUmlJarAssetOps::install_temp_file(
        &temporary,
        &destination,
    ))?;
    assert!(error.contains("cache install raced and existing file is invalid"));
    Ok(())
}

#[test]
#[cfg(unix)]
fn install_temp_file_reports_nonexistent_destination_error() -> Result<(), String> {
    let root = temp_root("install-error");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let temporary = root.join("temporary.jar");
    std::fs::write(&temporary, b"temporary").map_err(|error| error.to_string())?;
    set_mode(&root, 0o555)?;
    let result = PlantUmlJarAssetOps::install_temp_file(&temporary, &root.join("missing.jar"));
    set_mode(&root, 0o755)?;
    let error = error_message(result)?;
    assert!(error.contains("cache file could not be installed"));
    Ok(())
}

#[test]
fn cache_preparation_uses_verified_local_download_and_reuses_cache() -> Result<(), String> {
    let root = temp_root("prepared-cache");
    let path = root.join("plantuml.jar");
    let mut first_download = || Ok(b"fixture".to_vec());
    let mut second_download = || Err("cache should be reused".to_string());
    assert_eq!(
        PlantUmlJarAssetOps::prepare_cache_path(
            path.clone(),
            verify_fixture_bytes,
            &mut first_download
        )?,
        path
    );
    assert_eq!(
        PlantUmlJarAssetOps::prepare_cache_path(
            path.clone(),
            verify_fixture_bytes,
            &mut second_download
        )?,
        path
    );
    assert_eq!(
        std::fs::read(path).map_err(|error| error.to_string())?,
        b"fixture"
    );
    Ok(())
}

#[test]
fn cache_preparation_reports_existing_path_read_and_download_verify_errors() -> Result<(), String> {
    let directory = temp_root("existing-directory");
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let mut unused_download = || Err("download should not run".to_string());
    let mut invalid_download = || Ok(b"not fixture".to_vec());
    let mut unavailable_download = || Err("download unavailable".to_string());
    let read_error = error_message(PlantUmlJarAssetOps::prepare_cache_path(
        directory,
        verify_fixture_bytes,
        &mut unused_download,
    ))?;
    let verify_error = error_message(PlantUmlJarAssetOps::download_to_cache_with(
        &temp_root("verify-error").join("plantuml.jar"),
        verify_fixture_bytes,
        &mut invalid_download,
    ))?;
    let download_error = error_message(PlantUmlJarAssetOps::download_to_cache_with(
        &temp_root("download-error").join("plantuml.jar"),
        verify_fixture_bytes,
        &mut unavailable_download,
    ))?;
    assert!(!read_error.is_empty());
    assert_eq!(verify_error, "unexpected fixture bytes");
    assert_eq!(download_error, "download unavailable");
    Ok(())
}

#[test]
fn download_to_cache_reports_temporary_file_write_errors() -> Result<(), String> {
    let root = temp_root("temporary-write-error");
    let path = root.join("plantuml.jar");
    std::fs::create_dir_all(PlantUmlJarAssetOps::temp_path(&path))
        .map_err(|error| error.to_string())?;
    let mut download = || Ok(b"fixture".to_vec());
    let error = error_message(PlantUmlJarAssetOps::download_to_cache_with(
        &path,
        verify_fixture_bytes,
        &mut download,
    ))?;
    assert!(error.contains("PlantUML cache file is not writable"));
    Ok(())
}
