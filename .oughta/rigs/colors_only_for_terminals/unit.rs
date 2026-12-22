use super::*;

#[test]
fn colors_on_a_terminal() {
    // The environment as anstyle-query reads it (empty NO_COLOR and CLICOLOR_FORCE count as
    // unset; on Windows a missing TERM supports colors), given as variables.
    let colors_with = |is_terminal: bool, env: &[(&str, &str)]| {
        let var = |name: &str| env.iter().find(|(key, _)| *key == name).map(|(_, v)| *v);
        let set = |name: &str| var(name).is_some_and(|v| !v.is_empty());
        colors(
            is_terminal,
            &ColorEnv {
                no_color: set("NO_COLOR"),
                clicolor_force: set("CLICOLOR_FORCE"),
                clicolor: var("CLICOLOR").map(|v| v != "0"),
                term_supports_color: var("TERM").map_or(cfg!(windows), |t| t != "dumb"),
            },
        )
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
    // Unless CLICOLOR is set to anything but 0. CI changes nothing: `no_ci_mode` sees that src/
    // doesn't ask anstyle-query whether it runs in CI.
    assert!(colors_with(true, &[("TERM", "dumb"), ("CLICOLOR", "1")]));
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
