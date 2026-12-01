#[test]
#[ignore = "Set VERSIONCHANGER_ARCHIVE to a freshly packaged c7s.zip, then run explicitly"]
fn package_passes_calagopus_127_validation() {
    let path = std::env::var("VERSIONCHANGER_ARCHIVE").expect("VERSIONCHANGER_ARCHIVE");
    let mut package = shared::extensions::distr::ExtensionDistrFile::parse_from_reader(
        std::fs::File::open(path).unwrap(),
    )
    .unwrap();
    package.validate().unwrap();
    package
        .metadata_toml
        .check_panel_version(Some(&"1.2.7".parse().unwrap()))
        .unwrap();
    assert_eq!(package.metadata_toml.package_name, "ily.gfs.versionchanger");
    assert_eq!(package.metadata_toml.panel_version.to_string(), "=1.2.7");
    for version in ["1.2.1", "1.2.5", "1.2.6", "1.2.8", "1.3.0"] {
        assert!(
            package
                .metadata_toml
                .check_panel_version(Some(&version.parse().unwrap()))
                .is_err()
        );
    }

    // Keep extraction artifacts for inspection rather than deleting temporary files.
    let root = std::path::PathBuf::from(
        std::env::var("ARCHIVE_VALIDATION_ROOT").expect("ARCHIVE_VALIDATION_ROOT"),
    );
    let backend = root.join("versionchanger/backend");
    let frontend = root.join("versionchanger/frontend");
    assert!(!backend.exists() && !frontend.exists());
    std::fs::create_dir_all(&backend).unwrap();
    std::fs::create_dir_all(&frontend).unwrap();
    package.extract_backend(&backend).unwrap();
    package.extract_frontend(&frontend).unwrap();
    assert!(backend.join("src/lib.rs").is_file());
    assert!(frontend.join("src/index.tsx").is_file());
    assert!(
        frontend
            .join("public/ily_gfs_versionchanger_icon.jpg")
            .is_file()
    );
    assert!(
        frontend
            .join("public/ily_gfs_versionchanger_banner.jpg")
            .is_file()
    );
    assert_eq!(
        std::fs::metadata(frontend.join("public/ily_gfs_versionchanger_icon.jpg"))
            .unwrap()
            .len(),
        13_801,
    );
    assert_eq!(
        std::fs::metadata(frontend.join("public/ily_gfs_versionchanger_banner.jpg"))
            .unwrap()
            .len(),
        114_488,
    );
    let cargo = std::fs::read_to_string(backend.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("version = \"1.0.2\""));
    let frontend_package: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(frontend.join("package.json")).unwrap())
            .unwrap();
    assert_eq!(frontend_package["version"], "1.0.2");
}

#[test]
#[ignore = "Set SELFSERVICE_ARCHIVE to a freshly packaged c7s.zip, then run explicitly"]
fn selfservice_package_passes_calagopus_127_validation() {
    let path = std::env::var("SELFSERVICE_ARCHIVE").expect("SELFSERVICE_ARCHIVE");
    let mut package = shared::extensions::distr::ExtensionDistrFile::parse_from_reader(
        std::fs::File::open(path).unwrap(),
    )
    .unwrap();
    package.validate().unwrap();
    assert_eq!(package.metadata_toml.package_name, "ily.gfs.selfservice");
    assert_eq!(package.metadata_toml.panel_version.to_string(), "=1.2.7");
    package
        .metadata_toml
        .check_panel_version(Some(&"1.2.7".parse().unwrap()))
        .unwrap();
    for version in ["1.2.1", "1.2.5", "1.2.6", "1.2.8", "1.3.0"] {
        assert!(
            package
                .metadata_toml
                .check_panel_version(Some(&version.parse().unwrap()))
                .is_err()
        );
    }
    let root = std::path::PathBuf::from(
        std::env::var("ARCHIVE_VALIDATION_ROOT").expect("ARCHIVE_VALIDATION_ROOT"),
    );
    let backend = root.join("selfservice/backend");
    let frontend = root.join("selfservice/frontend");
    assert!(!backend.exists() && !frontend.exists());
    std::fs::create_dir_all(&backend).unwrap();
    std::fs::create_dir_all(&frontend).unwrap();
    package.extract_backend(&backend).unwrap();
    package.extract_frontend(&frontend).unwrap();
    assert!(backend.join("src/lib.rs").is_file());
    assert!(frontend.join("src/index.tsx").is_file());
    let cargo = std::fs::read_to_string(backend.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("version = \"1.1.9\""));
    let frontend_package: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(frontend.join("package.json")).unwrap())
            .unwrap();
    assert_eq!(frontend_package["version"], "1.1.9");
}
