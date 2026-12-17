//! Refund rules.

/// Whether an order delivered `days_since_delivery` days ago can still be refunded.
pub fn refund_allowed(days_since_delivery: u32) -> bool {
    days_since_delivery <= 30
}
