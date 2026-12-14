use std::path::Path;

#[test]
fn application_support_is_used_when_the_socket_path_fits() {
    let path = phin_ipc::socket_path_for_home(Path::new("/Users/phin"));

    assert_eq!(
        path,
        Path::new("/Users/phin/Library/Application Support/Phin/phin.sock")
    );
}

#[test]
fn a_long_home_path_falls_back_to_a_short_private_runtime_path() {
    let long_home = format!("/Users/{}", "a".repeat(120));
    let path = phin_ipc::socket_path_for_home(Path::new(&long_home));
    let text = path.to_string_lossy();

    assert!(text.starts_with("/tmp/phin-"));
    assert!(text.ends_with("/phin.sock"));
    assert!(text.len() < 104);
}
