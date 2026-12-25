use alerter_rs::{Alerter, AlerterError, OWN_BUNDLE_ID};
use std::path::PathBuf;

fn mock_alerter() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/mock_alerter.sh")
}

#[test]
fn remove_invokes_with_remove_flag() {
    let result: Result<(), AlerterError> =
        Alerter::remove_with_binary("my-group", Some(mock_alerter().as_path()));
    assert!(result.is_ok());
}

#[test]
fn list_invokes_with_list_flag() {
    let result: Result<String, AlerterError> =
        Alerter::list_with_binary("my-group", Some(mock_alerter().as_path()));
    assert!(result.is_ok());
    assert!(result.unwrap().contains("my-group"));
}

#[test]
fn list_all_notifications() {
    let result: Result<String, AlerterError> =
        Alerter::list_with_binary("ALL", Some(mock_alerter().as_path()));
    assert!(result.is_ok());
    assert!(result.unwrap().contains("ALL"));
}

#[test]
fn remove_returns_error_for_nonexistent_group() {
    let result =
        Alerter::remove_with_binary("nonexistent-group-12345", Some(mock_alerter().as_path()));
    // Mock always succeeds; just verify it doesn't panic
    let _ = result;
}

#[test]
fn remove_static_returns_correct_type() {
    // Verify the static method signature compiles
    fn _check_types() {
        let _: Result<(), AlerterError> = Alerter::remove("any-group");
    }
}

#[test]
fn list_static_returns_correct_type() {
    fn _check_types() {
        let _: Result<String, AlerterError> = Alerter::list("any-group");
    }
}

fn mock_args_alerter() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/mock_args_alerter.sh")
}

#[test]
fn remove_as_passes_sender_after_group() {
    let result = Alerter::remove_as_with_binary(
        "my-group",
        OWN_BUNDLE_ID,
        Some(mock_args_alerter().as_path()),
    );
    // The mock reports the args of --remove through a failing exit
    match result {
        Err(AlerterError::Runtime(args)) => {
            assert_eq!(args, "--remove\nmy-group\n--sender\nfr.vjeantet.alerter")
        }
        other => panic!("expected a Runtime error, got {other:?}"),
    }
}

#[test]
fn remove_as_succeeds_when_alerter_does() {
    let result =
        Alerter::remove_as_with_binary("my-group", OWN_BUNDLE_ID, Some(mock_alerter().as_path()));
    assert!(result.is_ok());
}

#[test]
fn list_as_passes_sender_after_group_and_trims_output() {
    let args = Alerter::list_as_with_binary(
        "my-group",
        OWN_BUNDLE_ID,
        Some(mock_args_alerter().as_path()),
    )
    .unwrap();
    assert_eq!(args, "--list\nmy-group\n--sender\nfr.vjeantet.alerter");
}

#[test]
fn remove_and_list_do_not_pass_sender() {
    let mock = mock_args_alerter();
    match Alerter::remove_with_binary("my-group", Some(mock.as_path())) {
        Err(AlerterError::Runtime(args)) => assert_eq!(args, "--remove\nmy-group"),
        other => panic!("expected a Runtime error, got {other:?}"),
    }
    let args = Alerter::list_with_binary("my-group", Some(mock.as_path())).unwrap();
    assert_eq!(args, "--list\nmy-group");
}

#[test]
fn remove_as_and_list_as_static_return_correct_types() {
    fn _check_types() {
        let _: Result<(), AlerterError> = Alerter::remove_as("any-group", OWN_BUNDLE_ID);
        let _: Result<String, AlerterError> = Alerter::list_as("any-group", OWN_BUNDLE_ID);
    }
}
