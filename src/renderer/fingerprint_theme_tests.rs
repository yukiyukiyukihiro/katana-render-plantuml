use super::*;

#[test]
fn render_fingerprint_changes_with_current_theme() {
    let _guard = mode_guard();
    let original = DiagramColorPreset::is_dark_mode();
    DiagramColorPreset::set_dark_mode(false);
    let light = CacheFingerprintOps::render(&input(None), "runtime", "checksum");
    DiagramColorPreset::set_dark_mode(true);
    let dark = CacheFingerprintOps::render(&input(None), "runtime", "checksum");
    DiagramColorPreset::set_dark_mode(original);
    assert_ne!(light, dark);
}

#[test]
fn mode_guard_accepts_poisoned_lock() {
    let poison = std::panic::catch_unwind(|| {
        let _guard = mode_guard();
        std::panic::resume_unwind(Box::new("poison mode guard"));
    });
    assert!(poison.is_err());
    let _guard = mode_guard();
}
