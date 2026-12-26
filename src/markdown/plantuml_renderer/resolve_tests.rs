use super::super::asset::PlantUmlJarAssetOps;
use super::super::test_support::{EnvOverride, PlantUmlEnvironmentLock};
use super::PlantUmlRuntimePathOps;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "resolve_environment_tests.rs"]
mod environment_tests;
#[path = "resolve_path_tests.rs"]
mod path_tests;
#[path = "resolve_runtime_paths_tests.rs"]
mod runtime_paths_tests;

static TEMP_ID: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "krr-plantuml-resolve-{name}-{}-{id}",
        std::process::id()
    ))
}
