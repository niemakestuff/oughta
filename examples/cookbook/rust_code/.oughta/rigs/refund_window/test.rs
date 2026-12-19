use refunds::refund_allowed;

#[test]
fn delivery_day_can_be_refunded() {
    assert!(refund_allowed(0));
}

#[test]
fn day_30_can_be_refunded() {
    assert!(refund_allowed(30));
}

#[test]
fn day_31_is_refused() {
    assert!(!refund_allowed(31));
}
