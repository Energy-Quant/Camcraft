## #5841 - The Haas source header: long values and values without a project

**Decided.** The Haas post's source header writes each `(SOURCE ...)`
comment at most 52 characters long. A `sourcePost` value is written whole
in 38-character pieces, one `SOURCE POST` line each, as `sourceProject` is
written in 35-character pieces (12 + 38 + the two parentheses = 52). A
`sourceProject` of only spaces is refused by name. A `sourceSha256` or a
`sourcePost` set without a `sourceProject` is refused by name. These
follow the review of PR #5842: before, a long post value broke the
52-character bound (and past 46 characters the control's 60-character
comment limit), and a sha or a post without a project was dropped with no
message.

**Considered and dropped.** Refusing a post value over 38 characters: a
`--cps` path is a normal value, and the header exists to name the source
exactly, so it is wrapped like the project. Ignoring a sha or a post
without a project (and saying so in the option text): a value that the
user set and that is not written is a silent wrong answer for a re-post
check, so it is refused.

**Cost to change.** Each rule is one test in `writeSource`
(`assets/posts/haas.cps`) and one pin in
`crates/post/tests/script_dialects/haas_source_header.rs`.
