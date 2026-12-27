use super::*;

#[test]
fn keeps_order() {
    let x: Vec<usize> = (0..1000).collect();
    assert_eq!(map(&x, |i| i * 2), x.iter().map(|i| i * 2).collect::<Vec<_>>());
    assert!(map(&[0u8; 0], |_| 1).is_empty());
}
