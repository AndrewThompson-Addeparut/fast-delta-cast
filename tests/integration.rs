use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("fast_delta_cast")
        .unwrap()
        .assert()
        .success();
}