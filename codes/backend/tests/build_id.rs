use lagaligo_backend::pick_build_id;

#[test]
fn explicit_env_wins_over_file() {
    assert_eq!(pick_build_id(Some("abc1234"), Some("def5678\n")), "abc1234");
}

#[test]
fn file_is_used_when_env_is_missing() {
    assert_eq!(pick_build_id(None, Some("def5678\n")), "def5678");
}

#[test]
fn empty_env_counts_as_unset() {
    assert_eq!(pick_build_id(Some(""), Some("def5678")), "def5678");
    assert_eq!(pick_build_id(Some("  "), Some("def5678")), "def5678");
}

#[test]
fn dev_means_no_commit_information() {
    assert_eq!(pick_build_id(None, None), "dev");
    assert_eq!(pick_build_id(Some(""), Some("\n")), "dev");
}
