use super::*;

#[test]
fn asks_only_when_input_and_output_are_terminals() {
    assert!(asks(true, true));
    // Questions written to a file or a pipe would wait for an answer nobody sees.
    assert!(!asks(true, false));
    assert!(!asks(false, true));
    assert!(!asks(false, false));
}
