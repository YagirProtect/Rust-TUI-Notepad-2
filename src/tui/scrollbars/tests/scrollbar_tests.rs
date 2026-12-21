use crate::contracts::ScrollMetrics;

#[test]
fn thumb_covers_fitting_content_and_reaches_both_ends() {
    assert_eq!(ScrollMetrics::new(10, 10, 20).thumb(8), (0, 8));
    assert_eq!(ScrollMetrics::new(100, 20, 0).thumb(10), (0, 2));
    assert_eq!(ScrollMetrics::new(100, 20, 80).thumb(10), (8, 2));
    assert_eq!(ScrollMetrics::new(100, 20, 500).offset, 80);
    assert_eq!(
        ScrollMetrics::new(usize::MAX, 1, usize::MAX).thumb(10),
        (9, 1)
    );
    assert_eq!(ScrollMetrics::new(100, 0, 0).thumb(10), (0, 0));
}
