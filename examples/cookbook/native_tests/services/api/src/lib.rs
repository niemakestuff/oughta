//! A stand-in for a service with its own native test suite.

/// The order total in cents, with a discount in percent.
pub fn total_in_cents(prices_in_cents: &[u64], discount_percent: u64) -> u64 {
    let sum: u64 = prices_in_cents.iter().sum();
    sum - sum * discount_percent / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_prices() {
        assert_eq!(total_in_cents(&[250, 750], 0), 1000);
    }

    #[test]
    fn applies_discount() {
        assert_eq!(total_in_cents(&[1000], 15), 850);
    }
}
