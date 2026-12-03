use rstest::rstest;
use vers_like_specifier::{VersionString, Vls};

#[rstest]
#[case::empty("\"\"")]
#[case::only_whitespace("\"   \"")]
#[case::invalid_character("\"1.0 beta\"")]
#[case::bare_reserved_character("\"1.0>2\"")]
#[case::malformed_percent_escape("\"1.0%zz\"")]
fn deserialize_invalid_version_string_is_error(#[case] input: &str) {
    assert!(serde_json::from_str::<VersionString>(input).is_err());
}

#[test]
fn deserialize_version_string_trims_whitespace() {
    let version: VersionString = serde_json::from_str("\"  1.0  \"").unwrap();
    assert_eq!(version.as_str(), "1.0");
}

#[rstest]
#[case::empty_constraints(r#"{"constraints":[]}"#, "Empty vls input")]
#[case::duplicate_versions(
    r#"{"constraints":[{"comparator":"GreaterThan","version":"1.0"},{"comparator":"LessThan","version":"1.0"}]}"#,
    "Duplicate constraint version"
)]
#[case::single_equal_constraint(
    r#"{"constraints":[{"comparator":"Equal","version":"1.0"}]}"#,
    "A single version '1.0' is not valid"
)]
#[case::invalid_nested_version(
    r#"{"constraints":[{"comparator":"GreaterThan","version":""}]}"#,
    "Empty version in constraint"
)]
fn deserialize_invalid_vls_is_error(#[case] input: &str, #[case] expected_message: &str) {
    let err = serde_json::from_str::<Vls>(input).unwrap_err();
    assert!(
        err.to_string().contains(expected_message),
        "unexpected error: {err}"
    );
}

#[test]
fn deserialize_valid_vls_round_trips() {
    let input = r#"{"constraints":[{"comparator":"GreaterThan","version":"1.0"},{"comparator":"LessThanOrEqual","version":"2.0"}]}"#;
    let vls: Vls = serde_json::from_str(input).unwrap();
    assert_eq!(vls.to_string(), ">1.0|<=2.0");
    assert_eq!(serde_json::to_string(&vls).unwrap(), input);
}
