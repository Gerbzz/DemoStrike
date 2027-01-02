// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/find-similar-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/find-similar-name.test.ts

fn get_levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let mut previous_row: Vec<usize> = (0..=b_chars.len()).collect();

    for i in 1..=a_chars.len() {
        let mut current_row = vec![0; b_chars.len() + 1];
        current_row[0] = i;
        for j in 1..=b_chars.len() {
            let substitution_cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            current_row[j] = (previous_row[j] + 1)
                .min(current_row[j - 1] + 1)
                .min(previous_row[j - 1] + substitution_cost);
        }
        previous_row = current_row;
    }

    previous_row[b_chars.len()]
}

/// Returns the name closest to the given input, used to suggest a command or an option when the user makes a typo.
/// Returns `None` when no name is close enough to be a likely typo.
pub fn find_similar_name<S: AsRef<str>>(input: &str, names: &[S]) -> Option<String> {
    const MAX_DISTANCE: usize = 2;
    let input_lower = input.to_lowercase();
    let mut closest_name: Option<String> = None;
    let mut closest_distance = usize::MAX;

    for name in names {
        let name_str = name.as_ref();
        let distance = get_levenshtein_distance(&input_lower, &name_str.to_lowercase());
        if distance < closest_distance {
            closest_name = Some(name_str.to_string());
            closest_distance = distance;
        }
    }

    if closest_distance <= MAX_DISTANCE {
        closest_name
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: &[&str] = &["analyze", "dl-valve", "dl-faceit", "help", "json", "xlsx", "video"];

    #[test]
    fn should_return_the_command_with_a_single_typo() {
        assert_eq!(find_similar_name("analyse", NAMES).as_deref(), Some("analyze"));
        assert_eq!(find_similar_name("dl-vlave", NAMES).as_deref(), Some("dl-valve"));
    }

    #[test]
    fn should_return_the_command_with_swapped_characters() {
        assert_eq!(find_similar_name("vidoe", NAMES).as_deref(), Some("video"));
    }

    #[test]
    fn should_ignore_the_case() {
        assert_eq!(find_similar_name("JSON", NAMES).as_deref(), Some("json"));
    }

    #[test]
    fn should_return_none_when_no_command_is_close_enough() {
        assert_eq!(find_similar_name("download", NAMES), None);
        assert_eq!(find_similar_name("foo", NAMES), None);
    }
}
