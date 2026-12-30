#![cfg(all(feature = "config_parsing", feature = "yaml_format"))]

use std::{
    env, fs, thread,
    time::{Duration, Instant},
};

use log::LevelFilter;

const CONFIG: &str = "refresh_rate: 50ms\nroot:\n  level: ";

// https://github.com/estk/log4rs/issues/297
#[test]
fn refresh_keeps_working_after_cwd_change() {
    let config_dir = tempfile::tempdir().unwrap();
    let other_dir = tempfile::tempdir().unwrap();
    let config_path = config_dir.path().join("log4rs.yaml");
    fs::write(&config_path, format!("{CONFIG}warn\n")).unwrap();

    // Initialize with a relative path, then move to another directory.
    env::set_current_dir(config_dir.path()).unwrap();
    log4rs::init_file("log4rs.yaml", Default::default()).unwrap();
    assert_eq!(log::max_level(), LevelFilter::Warn);
    env::set_current_dir(other_dir.path()).unwrap();

    // The refresh thread must still find the file it was started with.
    thread::sleep(Duration::from_millis(100));
    fs::write(&config_path, format!("{CONFIG}debug\n")).unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    while log::max_level() != LevelFilter::Debug {
        assert!(
            Instant::now() < deadline,
            "config was not reloaded after the working directory changed"
        );
        thread::sleep(Duration::from_millis(20));
    }
}
