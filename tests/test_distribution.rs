use python_pkginfo::{Distribution, DistributionType};

#[test]
fn test_parse_wheel() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0-py2.py3-none-any.whl").unwrap();
    assert_eq!(dist.r#type(), DistributionType::Wheel);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
    assert_eq!(dist.python_version(), "py2.py3");
}

#[test]
fn test_parse_wheel_with_vendored_pkgs() {
    let dist = Distribution::new("tests/fixtures/py-1.11.0-py2.py3-none-any.whl").unwrap();
    assert_eq!(dist.r#type(), DistributionType::Wheel);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "py");
    assert_eq!(dist.python_version(), "py2.py3");
}

#[test]
fn test_parse_egg() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0-py3.9.egg").unwrap();
    assert_eq!(dist.r#type(), DistributionType::Egg);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
    assert_eq!(dist.python_version(), "py3.9");
}

#[test]
fn test_parse_sdist_zip() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.zip").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
    assert_eq!(dist.python_version(), "source");
}

#[test]
fn test_zip_metadata_selection() {
    use std::io::Write;
    use zip::{write::SimpleFileOptions, ZipWriter};

    let path = std::env::temp_dir().join(format!("pkginfo-{}.zip", std::process::id()));
    let root = ("demo/PKG-INFO", "root");
    let egg = ("demo/demo.egg-info/PKG-INFO", "egg");
    let other = ("demo/other.egg-info/PKG-INFO", "other");
    for entries in [[egg, root], [root, egg], [egg, other]] {
        let file = std::fs::File::create_new(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        for (file, name) in entries {
            zip.start_file(file, SimpleFileOptions::default()).unwrap();
            writeln!(zip, "Metadata-Version: 2.1\nName: {name}\nVersion: 1.0\n").unwrap();
        }
        zip.finish().unwrap();
        let dist = Distribution::new(&path);
        std::fs::remove_file(&path).unwrap();
        if entries.contains(&root) {
            assert_eq!(dist.unwrap().metadata().name, "root");
        } else {
            assert!(matches!(
                dist,
                Err(python_pkginfo::Error::MultipleMetadataFiles(_))
            ));
        }
    }
}

#[cfg(feature = "deprecated-formats")]
#[test]
fn test_parse_sdist_tar() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.tar").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
}

#[test]
fn test_parse_sdist_tar_gz() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.tar.gz").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert_eq!(metadata.author.as_deref(), Some("Filipe Laíns"));
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
    assert_eq!(dist.python_version(), "source");
}

#[cfg(feature = "bzip2")]
#[test]
fn test_parse_sdist_tar_bz2() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.tar.bz2").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
    assert_eq!(dist.python_version(), "source");
}

#[cfg(feature = "xz")]
#[test]
fn test_parse_sdist_tar_lz() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.tar.lz").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
}

#[cfg(feature = "xz")]
#[test]
fn test_parse_sdist_tar_xz() {
    let dist = Distribution::new("tests/fixtures/build-0.4.0.tar.xz").unwrap();
    assert_eq!(dist.r#type(), DistributionType::SDist);
    let metadata = dist.metadata();
    assert_eq!(metadata.metadata_version, "2.1");
    assert_eq!(metadata.name, "build");
    assert!(metadata.home_page.is_none());
    assert!(metadata.download_url.is_none());
}
