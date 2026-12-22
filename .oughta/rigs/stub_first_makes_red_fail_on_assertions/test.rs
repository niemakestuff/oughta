use crate::helpers::agents::*;

#[test]
fn stub_first_makes_red_fail_on_assertions() {
    for topic in ["rig", "cookbook/rust_code"] {
        let text = help(topic);
        let line = text
            .lines()
            .find(|l| l.contains("stub"))
            .unwrap_or_else(|| panic!("`oughta help {topic}` suggests no stub"));
        assert_teaches(
            topic,
            line,
            &[
                "a stub of the API first",
                "compiles and does the wrong thing",
                "the red run fails on the assertions, not on compiling",
            ],
        );
    }
}
