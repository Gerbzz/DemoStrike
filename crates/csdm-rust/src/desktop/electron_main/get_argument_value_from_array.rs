// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/get-argument-value-from-array.ts

//! Extracts `--<argumentName>=<value>` CLI argument values from an argv array.

/// Find the first element in `values` starting with `--<argument_name>=` and return the substring
/// after the first `=`.
pub fn get_argument_value_from_array(values: &[String], argument_name: &str) -> Option<String> {
    let prefix = format!("--{argument_name}=");
    values.iter().find_map(|value| {
        if value.starts_with(&prefix) {
            value.find('=').map(|idx| value[idx + 1..].to_string())
        } else {
            None
        }
    })
}
