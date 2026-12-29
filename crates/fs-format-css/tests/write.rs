//! `write` is deterministic and a sheet round-trips: `read(write(x)) == x`.

use fs_format_css::{Limits, read, write};

fn round_trip(text: &str) {
    let first = read(text.as_bytes(), &Limits::default()).unwrap();
    let bytes = write(&first);
    let second = read(&bytes, &Limits::default()).unwrap();
    assert_eq!(first, second, "read(write(x)) == x for: {text}");
    assert_eq!(write(&second), bytes, "write is deterministic");
}

#[test]
fn a_plain_sheet_round_trips() {
    round_trip(
        ":root { --fs-radius: 4px; --fs-text: #112233 }\n.fs-card-title { color: var(--fs-text); font-size: 18px !important }",
    );
}

#[test]
fn every_at_rule_of_the_set_round_trips() {
    round_trip(
        "@media (min-width: 600px) { @supports (display: grid) { .a { display: grid } } }\n\
         @font-face { font-family: \"A\"; src: url(a.woff2) }\n\
         @keyframes spin { from { opacity: 0 } 50% { opacity: 1 } to { opacity: 0 } }\n\
         @property --fs-glow { syntax: \"<number>\"; inherits: false; initial-value: 0 }",
    );
}

#[test]
fn the_scene_look_declarations_and_rules_round_trip_unchanged() {
    round_trip(
        ":root { --fs-scene-glow: 0.4; --fs-scene-depth: 12px; --fs-scene-tint: rgb(10 20 30 / 50%) }\n\
         .fs-scene-window { --fs-scene-glow: 0.8; opacity: 0.9 }\n\
         .fs-scene-backdrop { background: linear-gradient(to bottom, #000, #111) }",
    );
}

#[test]
fn the_written_text_has_one_fixed_layout() {
    let sheet = read(b".a{color:red;background:blue}", &Limits::default()).unwrap();
    assert_eq!(
        String::from_utf8(write(&sheet)).unwrap(),
        ".a {\n  color: red;\n  background: blue;\n}\n"
    );
}
