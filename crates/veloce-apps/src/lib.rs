pub mod clipboard;
pub mod connect;
pub mod focus;
pub mod hub;
pub mod rescue;
pub mod share;
pub mod studio;
pub mod sync;
pub mod vault;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::tempdir;
    use veloce_core::config::VeloceConfig;
    use veloce_core::tokens::DesignTokens;

    #[test]
    fn vault_index_roundtrip() {
        let dir = tempdir().unwrap();
        let idx = vault::VaultIndex::load(dir.path()).unwrap();
        assert!(idx.items.is_empty());
        idx.save(dir.path()).unwrap();
        assert!(dir.path().join("index.json").exists());
    }

    #[test]
    fn sync_config_roundtrip() {
        let dir = tempdir().unwrap();
        let cfg_path = dir.path().join("sync.toml");
        let mut cfg = sync::SyncConfig::default();
        cfg.targets.push(sync::SyncTarget {
            name: "docs".into(),
            source: PathBuf::from("/home/user/Documents"),
            destination: "/mnt/backup/Documents".into(),
            delete_removed: false,
        });
        cfg.save_to(&cfg_path).unwrap();
        let loaded = sync::SyncConfig::load_from(&cfg_path).unwrap();
        assert_eq!(loaded.targets.len(), 1);
        assert_eq!(loaded.targets[0].name, "docs");
    }

    #[test]
    fn focus_session_lifecycle() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("focus.json");
        let mut st = focus::FocusState::default();
        let s = st.start("Deep Work", 25);
        assert!(s.active);
        assert_eq!(s.duration_minutes, 25);
        st.save_to(&p).unwrap();

        let mut loaded = focus::FocusState::load_from(&p).unwrap();
        assert!(loaded.current.is_some());
        loaded.stop(true);
        assert_eq!(loaded.completed_sessions, 1);
        assert!(loaded.current.is_none());
    }

    #[test]
    fn clipboard_pins_roundtrip() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("pins.json");
        let mut store = clipboard::ClipboardStore::default();
        store.add_pin("AETHER Blue", "#1034A6");
        store.save_to(&p).unwrap();
        let loaded = clipboard::ClipboardStore::load_from(&p).unwrap();
        assert_eq!(loaded.pins.len(), 1);
        assert_eq!(loaded.pins[0].content, "#1034A6");
    }

    #[test]
    fn studio_summary_reflects_core_and_tokens() {
        let cfg = VeloceConfig::default();
        let tokens = DesignTokens::aether_default();
        let summary = studio::StudioSummary::from_parts(&cfg, &tokens);
        assert_eq!(summary.egyptian_blue, "#1034A6");
        assert_eq!(summary.scarlet_accent, "#E62E2D");
        assert_eq!(summary.theme_name, "veloce-aether");
    }

    #[test]
    fn rescue_checks_run_without_panicking() {
        let checks = rescue::run_rescue_checks();
        assert!(!checks.is_empty());
    }
}
