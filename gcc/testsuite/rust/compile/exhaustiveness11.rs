#![feature(no_core)]
#![no_core]

// A guard can be false, so a guarded arm does not cover its pattern.

enum E {
    A,
    B,
}

fn missing_variant(e: E, x: bool) {
    match e {
        // { dg-error "non-exhaustive patterns: 'E::A' not covered" "" { target *-*-* } .-1 }
        E::A if x => {}
        E::B => {}
    }
}

fn with_fallback(e: E, x: bool) {
    match e {
        E::A if x => {}
        E::A => {}
        E::B => {}
    }
}

fn main() {}
