use super::{
    PLANTUML_DOWNLOAD_URL, PLANTUML_JAR_CHECKSUM, PLANTUML_JAR_VERSION, PlantUmlJarAssetOps,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "asset_cache_tests.rs"]
mod cache_tests;
#[path = "asset_metadata_tests.rs"]
mod metadata_tests;

static TEMP_ID: AtomicUsize = AtomicUsize::new(0);

fn error_message<T>(result: Result<T, String>) -> Result<String, String> {
    match result {
        Ok(_) => Err("expected operation to fail".to_string()),
        Err(error) => Ok(error),
    }
}

fn verify_fixture_bytes(bytes: &[u8]) -> Result<(), String> {
    if bytes == b"fixture" {
        return Ok(());
    }
    Err("unexpected fixture bytes".to_string())
}

fn download_to_invalid_cache_target(path: &Path) -> Result<String, String> {
    let mut download = || Err("download should not run".to_string());
    error_message(PlantUmlJarAssetOps::download_to_cache_with(
        path,
        verify_fixture_bytes,
        &mut download,
    ))
}

fn temp_root(name: &str) -> PathBuf {
    let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "krr-plantuml-asset-{name}-{}-{id}",
        std::process::id()
    ))
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    let mut permissions = std::fs::metadata(path)
        .map_err(|error| error.to_string())?
        .permissions();
    permissions.set_mode(mode);
    std::fs::set_permissions(path, permissions).map_err(|error| error.to_string())
}
