//! Metadata, diagnostic summary, and third-party notices for the About page.

pub const APP_NAME: &str = "SnaprKaps";
pub const TEAM_NAME: &str = "sakudone.studio";
pub const COPYRIGHT: &str = "© 2026 sakudone.studio";
pub const LICENSE_SPDX: &str = "MIT OR Apache-2.0";

pub const URL_GITHUB: &str = "https://github.com/intity01/SnaprKaps";
pub const URL_ISSUES: &str = "https://github.com/intity01/SnaprKaps/issues";
// Swapped to the live site privacy page in Phase 4 when published.
pub const URL_PRIVACY: &str = "https://github.com/intity01/SnaprKaps/blob/main/SECURITY.md";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub name: &'static str,
    pub license: &'static str,
    pub url: &'static str,
}

/// Direct runtime dependencies of the SnaprKaps workspace, sorted alphabetically.
pub const THIRD_PARTY_NOTICES: &[Notice] = &[
    Notice {
        name: "ab_glyph",
        license: "Apache-2.0",
        url: "https://github.com/alexheretic/ab-glyph",
    },
    Notice {
        name: "egui",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/emilk/egui",
    },
    Notice {
        name: "egui-directx11",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/Nekomaru-PKU/egui-directx11",
    },
    Notice {
        name: "image",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/image-rs/image",
    },
    Notice {
        name: "miniz_oxide",
        license: "MIT OR Zlib OR Apache-2.0",
        url: "https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide",
    },
    Notice {
        name: "phantom-kit",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/intity01/phantom-kit",
    },
    Notice {
        name: "png",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/image-rs/image-png",
    },
    Notice {
        name: "tiny-skia",
        license: "BSD-3-Clause",
        url: "https://github.com/RazrFalcon/tiny-skia",
    },
    Notice {
        name: "toml",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/toml-rs/toml",
    },
    Notice {
        name: "toml_edit",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/toml-rs/toml",
    },
    Notice {
        name: "windows",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/microsoft/windows-rs",
    },
    Notice {
        name: "windows-core",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/microsoft/windows-rs",
    },
    Notice {
        name: "windows-numerics",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/microsoft/windows-rs",
    },
];

pub fn format_system_info(version: &str, build: &str, is_store: bool) -> String {
    let dist = if is_store {
        "Microsoft Store"
    } else {
        "Desktop app, outside the Microsoft Store"
    };
    let arch = std::env::consts::ARCH;
    format!(
        "{APP_NAME} v{version} ({build})\n\
         Team: {TEAM_NAME}\n\
         Distribution: {dist}\n\
         Architecture: Windows {arch}\n\
         License: {LICENSE_SPDX}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_info_contains_identity_version_and_distribution() {
        let store = format_system_info("0.1.0", "abc1234", true);
        assert!(store.contains("SnaprKaps v0.1.0 (abc1234)"));
        assert!(store.contains("sakudone.studio"));
        assert!(store.contains("Microsoft Store"));
        assert!(store.contains("MIT OR Apache-2.0"));

        let standalone = format_system_info("0.1.0", "dev", false);
        assert!(standalone.contains("Desktop app, outside the Microsoft Store"));
    }

    #[test]
    fn third_party_notices_are_sorted_and_https() {
        assert!(!THIRD_PARTY_NOTICES.is_empty());
        for w in THIRD_PARTY_NOTICES.windows(2) {
            assert!(
                w[0].name < w[1].name,
                "not sorted: {} vs {}",
                w[0].name,
                w[1].name
            );
        }
        for n in THIRD_PARTY_NOTICES {
            assert!(!n.license.is_empty());
            assert!(n.url.starts_with("https://"), "bad url for {}", n.name);
        }
    }
}
