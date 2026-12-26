use super::*;

#[test]
fn api_cache_dir_overrides_default_cache_path() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr_jar = EnvOverride::unset("KRR_PLANTUML_JAR");
    let _kdr_jar = EnvOverride::unset("KDR_PLANTUML_JAR");
    let _plantuml_jar = EnvOverride::unset("PLANTUML_JAR");
    let _krr_cache = EnvOverride::unset("KRR_PLANTUML_CACHE_DIR");
    let _kdr_cache = EnvOverride::unset("KDR_PLANTUML_CACHE_DIR");
    let default_path = PlantUmlJarAssetOps::cache_path(None);
    let cache_dir = PathBuf::from("/tmp/krr-api-cache");
    assert_eq!(
        PlantUmlRuntimePathOps::effective_jar_path(&default_path, Some(cache_dir.as_path())),
        PlantUmlJarAssetOps::cache_path(Some(cache_dir.as_path()))
    );
    Ok(())
}

#[test]
fn jar_env_prefers_krr_over_kdr() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr = EnvOverride::set("KRR_PLANTUML_JAR", "/tmp/krr.jar");
    let _kdr = EnvOverride::set("KDR_PLANTUML_JAR", "/tmp/kdr.jar");
    let _plantuml = EnvOverride::set("PLANTUML_JAR", "/tmp/plantuml.jar");
    assert_eq!(
        PlantUmlRuntimePathOps::surface_jar_path(),
        PathBuf::from("/tmp/krr.jar")
    );
    Ok(())
}

#[test]
fn jar_env_uses_kdr_when_krr_is_missing() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr = EnvOverride::unset("KRR_PLANTUML_JAR");
    let _kdr = EnvOverride::set("KDR_PLANTUML_JAR", "/tmp/kdr.jar");
    let _plantuml = EnvOverride::set("PLANTUML_JAR", "/tmp/plantuml.jar");
    assert_eq!(
        PlantUmlRuntimePathOps::surface_jar_path(),
        PathBuf::from("/tmp/kdr.jar")
    );
    Ok(())
}

#[test]
fn jvm_env_prefers_krr_over_kdr() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr = EnvOverride::set("KRR_PLANTUML_JVM", "/tmp/krr-jvm");
    let _kdr = EnvOverride::set("KDR_PLANTUML_JVM", "/tmp/kdr-jvm");
    let candidates = PlantUmlRuntimePathOps::jvm_candidates();
    assert_eq!(candidates.first(), Some(&PathBuf::from("/tmp/krr-jvm")));
    assert_eq!(candidates.get(1), Some(&PathBuf::from("/tmp/kdr-jvm")));
    Ok(())
}

#[test]
fn environment_fallbacks_include_plantuml_and_java_home() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr_jar = EnvOverride::unset("KRR_PLANTUML_JAR");
    let _kdr_jar = EnvOverride::unset("KDR_PLANTUML_JAR");
    let _plantuml = EnvOverride::set("PLANTUML_JAR", "/tmp/plantuml-fallback.jar");
    let _krr_jvm = EnvOverride::unset("KRR_PLANTUML_JVM");
    let _kdr_jvm = EnvOverride::unset("KDR_PLANTUML_JVM");
    let _java_home = EnvOverride::set("JAVA_HOME", "/tmp/krr-test-jdk");
    let candidates = PlantUmlRuntimePathOps::jvm_candidates();
    assert_eq!(
        PlantUmlRuntimePathOps::surface_jar_path(),
        PathBuf::from("/tmp/plantuml-fallback.jar")
    );
    assert!(
        candidates
            .iter()
            .any(|path| path.starts_with("/tmp/krr-test-jdk"))
    );
    Ok(())
}

#[test]
fn jvm_candidates_allow_missing_java_home() -> Result<(), String> {
    let _guard = PlantUmlEnvironmentLock::acquire()?;
    let _krr_jvm = EnvOverride::unset("KRR_PLANTUML_JVM");
    let _kdr_jvm = EnvOverride::unset("KDR_PLANTUML_JVM");
    let _java_home = EnvOverride::unset("JAVA_HOME");
    assert!(
        PlantUmlRuntimePathOps::jvm_candidates()
            .iter()
            .all(|path| !path.starts_with("/tmp/krr-test-jdk"))
    );
    Ok(())
}
