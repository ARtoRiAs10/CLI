#[cfg(test)]
mod integration {
    use assert_cmd::Command;
    use predicates::str::contains;

    #[test]
    fn unknown_framework_fails() {
        Command::cargo_bin("devkit")
            .unwrap()
            .args(["init", "--framework", "bogus_framework", "--name", "proj"])
            .assert()
            .failure()
            .stderr(contains("Unknown framework"));
    }

    #[test]
    fn missing_required_args_fails() {
        Command::cargo_bin("devkit")
            .unwrap()
            .arg("init")
            .assert()
            .failure();
    }
}
