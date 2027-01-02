// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-mean.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/round-number.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/round-number-percentage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/sum-by.ts

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.ts
/// Shortest rotation in degrees from an angle to another, in `[-180, 180)`.
pub fn get_angle_delta(from: f64, to: f64) -> f64 {
    let delta = ((((to - from) % 360.0) + 540.0) % 360.0) - 180.0;
    if delta == 0.0 { 0.0 } else { delta }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-mean.ts
pub fn get_mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    let total: f64 = values.iter().copied().sum();
    Some(total / values.len() as f64)
}

/// JavaScript `Math.round` semantics (half toward +infinity), normalizing `-0.0` to `0.0`.
#[inline]
fn js_round(x: f64) -> f64 {
    let rounded = (x + 0.5).floor();
    if rounded == 0.0 { 0.0 } else { rounded }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/round-number.ts
pub fn round_number(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None => js_round(number),
        Some(p) if p <= 0 => js_round(number),
        Some(p) => {
            let precision = 10_f64.powi(p);
            let result = js_round((number + f64::EPSILON) * precision) / precision;
            if result == 0.0 { 0.0 } else { result }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/round-number-percentage.ts
pub fn round_number_percentage(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    round_number(number * 100.0, places)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/sum-by.ts
pub fn sum_by<T>(items: &[T], get_value: impl Fn(&T) -> f64) -> f64 {
    items.iter().fold(0.0, |total, item| total + get_value(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.test.ts
    #[test]
    fn get_angle_delta_returns_difference_between_two_angles() {
        assert_eq!(get_angle_delta(10.0, 30.0), 20.0);
        assert_eq!(get_angle_delta(30.0, 10.0), -20.0);
        assert_eq!(get_angle_delta(45.0, 45.0), 0.0);
    }

    #[test]
    fn get_angle_delta_uses_shortest_rotation_across_wrap_around() {
        assert_eq!(get_angle_delta(170.0, -170.0), 20.0);
        assert_eq!(get_angle_delta(-170.0, 170.0), -20.0);
        assert_eq!(get_angle_delta(350.0, 10.0), 20.0);
        assert_eq!(get_angle_delta(10.0, 350.0), -20.0);
    }

    #[test]
    fn get_angle_delta_returns_minus_180_for_opposite_angles() {
        assert_eq!(get_angle_delta(0.0, 180.0), -180.0);
        assert_eq!(get_angle_delta(180.0, 0.0), -180.0);
    }

    #[test]
    fn get_angle_delta_ignores_full_turns() {
        assert_eq!(get_angle_delta(0.0, 730.0), 10.0);
        assert_eq!(get_angle_delta(730.0, 0.0), -10.0);
    }

    #[test]
    fn mean_round_percentage_and_sum_by() {
        assert_eq!(get_mean(&[]), None);
        assert_eq!(get_mean(&[2.0, 4.0, 6.0]), Some(4.0));

        assert_eq!(round_number(f64::NAN, Some(2)), 0.0);
        assert_eq!(round_number(1.2345, Some(2)), 1.23);
        assert_eq!(round_number(1.235, Some(2)), 1.24);
        assert_eq!(round_number(1.6, None), 2.0);
        assert_eq!(round_number(1.6, Some(0)), 2.0);

        assert_eq!(round_number_percentage(f64::NAN, Some(1)), 0.0);
        assert_eq!(round_number_percentage(0.4567, Some(1)), 45.7);
        assert_eq!(round_number_percentage(0.5, None), 50.0);

        let items = [("a", 1.5), ("b", 2.5), ("c", 3.0)];
        assert_eq!(sum_by(&items, |x| x.1), 7.0);
    }
}
