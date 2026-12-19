// The tests that decide oughts' verdicts live in their rig folders, inside the hashing boundary.
// This file only wires each one in as a module of one test target: a rig whose line is missing
// runs no test, and fails.
#[path = "../.oughta/rigs/refund_window/test.rs"]
mod refund_window;
