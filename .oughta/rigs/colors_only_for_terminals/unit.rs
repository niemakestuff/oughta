use super::*;

#[test]
fn colors_on_a_terminal() {
    let colors_with = |is_terminal: bool, env: &[(&str, &str)]| {
        colors(is_terminal, |name| {
            env.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        })
    };
    let term = ("TERM", "xterm-256color");
    // A terminal whose TERM has colors gets them; a pipe doesn't.
    assert!(colors_with(true, &[term]));
    assert!(colors_with(true, &[term, ("CLICOLOR", "1")]));
    assert!(colors_with(true, &[term, ("NO_COLOR", "")]));
    assert!(!colors_with(false, &[term]));
    assert!(!colors_with(false, &[term, ("CLICOLOR", "1")]));
    // On a terminal, CLICOLOR=0, TERM=dumb and NO_COLOR turn colors off.
    assert!(!colors_with(true, &[term, ("CLICOLOR", "0")]));
    assert!(!colors_with(true, &[("TERM", "dumb")]));
    assert!(!colors_with(true, &[term, ("NO_COLOR", "1")]));
    assert!(!colors_with(
        true,
        &[term, ("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")]
    ));
    // CLICOLOR_FORCE wins over all but NO_COLOR, on a terminal or not; empty, it counts as unset.
    assert!(colors_with(
        true,
        &[("TERM", "dumb"), ("CLICOLOR_FORCE", "1")]
    ));
    assert!(colors_with(
        false,
        &[("CLICOLOR", "0"), ("CLICOLOR_FORCE", "1")]
    ));
    assert!(!colors_with(
        true,
        &[("TERM", "dumb"), ("CLICOLOR_FORCE", "")]
    ));
    // Without TERM, only Windows assumes a terminal has colors.
    assert_eq!(colors_with(true, &[]), cfg!(windows));
}
