use super::*;

#[test]
fn chains_count_links_outside_strings() {
    let chain = |link: &str, n: usize| format!("x = a{}\n", link.repeat(n));
    for link in [" + 1", " == 1", " and x", ".y", "(1)", "[0]"] {
        assert_eq!(too_deep(&chain(link, 1000)), None, "{link}");
        let over = too_deep(&chain(link, 1001));
        assert_eq!(over, Some((1, Deep::Chain)), "{link}");
    }
    // `if` and `else` are a link each, and so are unary operators.
    assert_eq!(too_deep(&chain(" if x else 1", 500)), None);
    let over = Some((1, Deep::Chain));
    assert_eq!(too_deep(&chain(" if x else 1", 501)), over);
    assert_eq!(too_deep(&format!("x = {}1\n", "- ".repeat(1001))), over);
    assert_eq!(too_deep(&format!("x = {}1\n", "not ".repeat(1001))), over);
    // Links of enclosing expressions count; commas, colons and `=` start a new chain.
    let half = " + 1".repeat(501);
    assert_eq!(too_deep(&format!("x = 1{half} + (1{half})\n")), over);
    for text in [
        format!("x = [1{half}, 1{half}]\n"),
        format!("x = {{1: 1{half}, 2: 1{half}}}\n"),
        format!("x = 1{half}\ny = 1{half}\n"),
        format!("x = f(a = 1{half}, b = 1{half})\n"),
    ] {
        assert_eq!(too_deep(&text), None, "{text}");
    }
    // Numbers, strings and comments aren't links.
    assert_eq!(
        too_deep(&format!("x = [{}]\n", "1.5e-3, ".repeat(2000))),
        None
    );
    let ops = " + .".repeat(2000);
    assert_eq!(too_deep(&format!("x = \"{ops}\"  # {ops}\n")), None);
    // `elif`s in a row are links, also for what's nested in them.
    let elifs = |n: usize, tail: &str| {
        format!(
            "def f(n: int) -> int:\n    if n == 0:\n        return 0\n{}    else:\n        return 1{tail}\n",
            "    elif n == 1:\n        return 1\n".repeat(n),
        )
    };
    let tail = " + 1".repeat(10);
    assert_eq!(too_deep(&elifs(980, &tail)), None);
    assert!(matches!(
        too_deep(&elifs(1000, &tail)),
        Some((_, Deep::Chain))
    ));
    // The `==` of the 1000th `elif` is its 1001st link.
    assert_eq!(too_deep(&elifs(999, "")), None);
    assert_eq!(too_deep(&elifs(1000, "")), Some((2002, Deep::Chain)));
    let apart = "    if n == 0:\n        return 0\n    elif n == 1:\n        return 1\n";
    let apart = format!("def f(n: int) -> int:\n{}", apart.repeat(1000));
    assert_eq!(too_deep(&apart), None);
}
