#[cfg(target_os = "linux")]
mod linux {
    use ch34x_installer::{InstallerPlatform, os::CurrentPlatform};

    #[test]
    fn native_linux_bootstrap_returns_health() {
        let platform = CurrentPlatform;
        let report = platform
            .bootstrap(false)
            .expect("linux bootstrap should not fail");
        assert_eq!(report.os, "linux");
        assert!(!report.prerequisites.is_empty());
    }

    #[test]
    fn native_linux_detect_runs() {
        let platform = CurrentPlatform;
        let devices = platform
            .detect_devices()
            .expect("linux detect should not fail");
        // No device connected is a valid scenario.
        assert!(devices.len() <= 64);
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use ch34x_installer::{InstallerPlatform, os::CurrentPlatform};

    #[test]
    fn native_windows_bootstrap_runs() {
        let platform = CurrentPlatform;
        let report = platform
            .bootstrap(false)
            .expect("windows bootstrap should not fail");
        assert_eq!(report.os, "windows");
    }

    #[test]
    fn native_windows_detect_runs() {
        let platform = CurrentPlatform;
        let devices = platform
            .detect_devices()
            .expect("windows detect should not fail");
        assert!(devices.len() <= 256);
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use ch34x_installer::{InstallerPlatform, os::CurrentPlatform};

    #[test]
    fn native_macos_bootstrap_runs() {
        let platform = CurrentPlatform;
        let report = platform
            .bootstrap(false)
            .expect("macos bootstrap should not fail");
        assert_eq!(report.os, "macos");
    }

    #[test]
    fn native_macos_detect_runs() {
        let platform = CurrentPlatform;
        let devices = platform
            .detect_devices()
            .expect("macos detect should not fail");
        assert!(devices.len() <= 256);
    }
}
