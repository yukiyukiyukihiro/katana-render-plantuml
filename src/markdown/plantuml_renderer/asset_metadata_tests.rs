use super::*;

#[test]
fn plantuml_asset_metadata_is_pinned() {
    assert_eq!(PLANTUML_JAR_CHECKSUM.len(), 64);
    assert!(PLANTUML_DOWNLOAD_URL.contains(PLANTUML_JAR_VERSION));
}

#[test]
fn cache_path_uses_explicit_root_and_pinned_version() {
    assert_eq!(
        PlantUmlJarAssetOps::cache_path(Some(Path::new("/tmp/krr-cache"))),
        Path::new("/tmp/krr-cache")
            .join(PLANTUML_JAR_VERSION)
            .join("plantuml.jar")
    );
    assert_eq!(
        PlantUmlJarAssetOps::digest_bytes(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn cached_jar_must_match_pinned_checksum() -> Result<(), String> {
    let root = temp_root("cached-invalid");
    let path = PlantUmlJarAssetOps::cache_path(Some(&root));
    let parent = path.parent().ok_or("cache path has no parent")?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    std::fs::write(&path, b"invalid jar").map_err(|error| error.to_string())?;
    let error = error_message(PlantUmlJarAssetOps::prepare_cache_jar(Some(&root)))?;
    assert!(error.contains("plantuml.jar checksum mismatch"));
    Ok(())
}

#[test]
fn rejects_missing_or_invalid_cache_targets_without_downloading() -> Result<(), String> {
    let missing_parent = download_to_invalid_cache_target(Path::new(""))?;
    let root = temp_root("invalid-parent");
    let blocker = root.join("blocker");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    std::fs::write(&blocker, b"not a directory").map_err(|error| error.to_string())?;
    let invalid_parent = download_to_invalid_cache_target(&blocker.join("plantuml.jar"))?;
    assert!(missing_parent.contains("has no parent"));
    assert!(invalid_parent.contains("cache directory is not writable"));
    Ok(())
}
