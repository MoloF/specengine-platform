//! The ledger's test.

// @verifies LAW-U
#[test]
fn t_u() {
    assert_eq!(code_claims::ledger::k(), 2);
}
