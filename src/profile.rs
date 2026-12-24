//! Gemeinsame Datenablage für Einzelspieler, KI-Saisons und Geister.
use std::path::PathBuf;

pub fn local_app_data() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    #[cfg(target_os = "macos")]
    let local = macos_root(local, std::env::var_os("HOME").map(PathBuf::from));
    local
}

// Spielstände und Optionen müssen auch aus einem schreibgeschützten
// App-Bundle heraus gespeichert werden können.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn macos_root(local: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    local.or_else(|| {
        home.filter(|p| p.is_absolute())
            .map(|p| p.join("Library/Application Support"))
    })
}

pub fn data_dir() -> Option<PathBuf> {
    let path = local_app_data();
    #[cfg(target_os = "linux")]
    let path = linux_root(
        path,
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    );
    Some(path?.join("Gipfelsturm"))
}

#[cfg(target_os = "linux")]
fn linux_root(
    local: Option<PathBuf>,
    xdg: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    local
        .or_else(|| xdg.filter(|p| p.is_absolute()))
        .or_else(|| {
            home.filter(|p| p.is_absolute())
                .map(|p| p.join(".local/share"))
        })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn macos_uses_application_support_and_honors_an_explicit_profile_root() {
        let home = Some(PathBuf::from("/Users/test"));
        assert_eq!(
            macos_root(None, home.clone()),
            Some("/Users/test/Library/Application Support".into())
        );
        let explicit = Some(PathBuf::from("/tmp/profile"));
        assert_eq!(macos_root(explicit.clone(), home), explicit);
        assert!(macos_root(None, Some("relative".into())).is_none());
        assert!(macos_root(None, None).is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn respects_existing_profiles_without_requiring_a_windows_variable() {
        let local = Some(PathBuf::from("/legacy"));
        let xdg = Some(PathBuf::from("/data"));
        let home = Some(PathBuf::from("/home/test"));
        assert_eq!(linux_root(local.clone(), xdg.clone(), home.clone()), local);
        assert_eq!(linux_root(None, xdg.clone(), home.clone()), xdg);
        assert_eq!(
            linux_root(None, Some("relative".into()), home),
            Some("/home/test/.local/share".into())
        );
        assert!(linux_root(None, None, None).is_none());
    }
}
