#![doc = include_str!("../README.md")]

/// One ordered outcome of two ordinary six-sided dice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roll {
    /// Value on the first die.
    pub first: u8,
    /// Value on the second die.
    pub second: u8,
}

/// Counts and the actual pairs that match the requested distances.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    /// Pairs in ascending first-die, then second-die order.
    pub rolls: Vec<Roll>,
    /// Number of matching outcomes with a target on an individual die.
    pub direct: u8,
    /// Number where only the sum matches, excluding all direct matches.
    pub sum_only: u8,
}
impl Coverage {
    /// Probability over the 36 equally likely ordered pairs.
    pub fn probability(&self) -> f64 {
        self.rolls.len() as f64 / 36.0
    }
}

/// List matching ordered pairs, split into disjoint categories.
/// Returns the first input outside 1..=12. An empty list matches nothing.
pub fn coverage(targets: &[u8]) -> Result<Coverage, u8> {
    let mut hit = [false; 13];
    for &n in targets {
        if !(1..=12).contains(&n) {
            return Err(n);
        }
        hit[n as usize] = true;
    }
    let mut result = Coverage {
        rolls: Vec::new(),
        direct: 0,
        sum_only: 0,
    };
    for first in 1..=6 {
        for second in 1..=6 {
            if hit[first as usize] || hit[second as usize] {
                result.direct += 1;
            } else if hit[(first + second) as usize] {
                result.sum_only += 1;
            } else {
                continue;
            }
            result.rolls.push(Roll { first, second });
        }
    }
    Ok(result)
}

/// Count matching pairs without double counting a roll that matches multiple targets.
pub fn count_rolls(targets: &[u8]) -> Result<u8, u8> {
    coverage(targets).map(|c| c.direct + c.sum_only)
}

#[test]
fn boundaries() {
    assert_eq!(count_rolls(&[]), Ok(0));
    assert_eq!(count_rolls(&[1]), Ok(11));
    assert_eq!(count_rolls(&[6, 6]), Ok(16));
    assert_eq!(count_rolls(&[12]), Ok(1));
    assert_eq!(count_rolls(&[1, 2, 3, 4, 5, 6]), Ok(36));
    assert_eq!(count_rolls(&[0]), Err(0));
    assert_eq!(count_rolls(&[13]), Err(13));
}

#[test]
fn all_target_subsets() {
    for mask in 0..4096 {
        let t: Vec<u8> = (1..=12).filter(|n| mask & (1 << (n - 1)) != 0).collect();
        let result = coverage(&t).unwrap();
        let mut reference = Vec::new();
        let mut direct = 0;
        for first in 1..=6 {
            for second in 1..=6 {
                let is_direct = t.contains(&first) || t.contains(&second);
                if is_direct {
                    direct += 1;
                }
                if is_direct || t.contains(&(first + second)) {
                    reference.push(Roll { first, second });
                }
            }
        }
        assert_eq!(result.rolls, reference);
        assert_eq!(result.direct, direct);
        assert_eq!((result.direct + result.sum_only) as usize, reference.len());
    }
}
