
            /// Returns the `rustc` SemVer version and additional metadata
            /// like the git short hash and build date.
            pub fn version_meta() -> VersionMeta {
                VersionMeta {
                    semver: Version {
                        major: 1,
                        minor: 91,
                        patch: 0,
                        pre: vec![],
                        build: vec![],
                    },
                    host: "aarch64-apple-darwin".to_owned(),
                    short_version_string: "rustc 1.91.0 (f8297e351 2025-10-28)".to_owned(),
                    commit_hash: Some("f8297e351a40c1439a467bbbb6879088047f50b3".to_owned()),
                    commit_date: Some("2025-10-28".to_owned()),
                    build_date: None,
                    channel: Channel::Stable,
                }
            }
            