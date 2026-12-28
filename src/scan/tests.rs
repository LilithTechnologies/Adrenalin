use super::whole::whole_file;

const CODE: [bool; 3] = [true, false, true];

#[test]
fn without_weights_the_verdict_decides() {
    assert_eq!(whole_file(None, &[0.9, 0.9, 0.9], &CODE, 0.0), 0.5);
}

#[test]
fn lines_and_verdict_are_weighed_together() {
    let p = whole_file(Some([1.0, 0.5, -1.0]), &[0.5, 0.999, 0.880_797], &CODE, 4.0);
    assert!((p - 0.880_797).abs() < 1e-4, "{p}");
}

#[test]
fn certain_lines_stay_finite() {
    assert!(whole_file(Some([1.0, 1.0, 0.0]), &[1.0, 1.0, 1.0], &CODE, 1.0).is_finite());
}
