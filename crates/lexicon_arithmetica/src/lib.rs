//! Checked calculations independent of language, currency and dialogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Sale {
    pub units: i64,
    pub gross: i64,
    pub net: i64,
}

impl Sale {
    pub fn calculate(counts: &[i64], price: i64, expense: i64) -> Option<Self> {
        if counts.is_empty() || price < 0 || expense < 0 || counts.iter().any(|&n| n < 0) {
            return None;
        }
        let units = counts.iter().try_fold(0i64, |a, &n| a.checked_add(n))?;
        let gross = units.checked_mul(price)?;
        let net = gross.checked_sub(expense)?;
        Some(Self { units, gross, net })
    }
}

/// Compute a ratio of a whole quantity without truncation or intermediate i64 overflow.
pub fn scale(value: i64, numerator: i64, denominator: i64) -> Option<i64> {
    if denominator <= 0 {
        return None;
    }
    let n = i128::from(value) * i128::from(numerator);
    let d = i128::from(denominator);
    (n % d == 0).then(|| i64::try_from(n / d).ok()).flatten()
}

#[test]
fn arithmetic_boundaries() {
    assert_eq!(Sale::calculate(&[12, 8], 3, 15).unwrap().net, 45);
    assert!(Sale::calculate(&[i64::MAX, 1], 1, 0).is_none());
    assert!(Sale::calculate(&[i64::MAX], 2, 0).is_none());
    assert_eq!(scale(80, 25, 100), Some(20));
    assert_eq!(scale(i64::MAX, 2, 2), Some(i64::MAX));
    assert_eq!(scale(7, 1, 2), None);
    assert_eq!(scale(7, 1, 0), None);
}
