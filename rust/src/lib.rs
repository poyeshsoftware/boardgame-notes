//! Exact counts over the 36 equally likely outcomes of two fair dice.

/// Count each ordered pair once when a die or the sum is in targets.
/// Returns the first invalid distance outside 1..=12.
/// This ignores blocked points and the extra moves on doubles.
///
/// ```
/// assert_eq!(gammon_rolls::count_rolls(&[6]), Ok(16));
/// ```
pub fn count_rolls(targets: &[u8]) -> Result<u8, u8> {
    let mut hit = [false; 13];
    for &n in targets {
        if !(1..=12).contains(&n) {
            return Err(n);
        }
        hit[n as usize] = true;
    }
    let mut count = 0;
    for a in 1..=6 {
        for b in 1..=6 {
            if hit[a] || hit[b] || hit[a + b] {
                count += 1;
            }
        }
    }
    Ok(count)
}

#[test]
fn outcomes() {
    assert_eq!(count_rolls(&[]), Ok(0));
    assert_eq!(count_rolls(&[1]), Ok(11));
    assert_eq!(count_rolls(&[6, 6]), Ok(16));
    assert_eq!(count_rolls(&[12]), Ok(1));
    assert_eq!(count_rolls(&[1, 2, 3, 4, 5, 6]), Ok(36));
    assert_eq!(count_rolls(&[0]), Err(0));
    assert_eq!(count_rolls(&[13]), Err(13));
}
