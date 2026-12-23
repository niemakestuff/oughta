# One target's THIRD-PARTY-LICENSES.txt, from cargo-about's JSON for every target (the input) and
# $crates, the "name version" lines of the crates that target's binary is built from. Each license
# is followed by the crates that use it, in cargo-about's order.
($crates | split("\n") | map(select(. != "") | {key: ., value: true}) | from_entries) as $in
| "Third-party licenses\n\noughta's binary is built from the crates below. Each license is followed by the crates that use it.\n"
  + ([.licenses[]
      | .used_by |= map(select($in["\(.crate.name) \(.crate.version)"]))
      | select(.used_by != [])
      | "\n================================================================================\n\(.name) (\(.id)), used by:\n"
        + ([.used_by[] | "- \(.crate.name) \(.crate.version)\n"] | join(""))
        + "\n\(.text)\n"]
     | join(""))
