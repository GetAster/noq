#![no_main]
#![cfg(fuzzing)]

//! Selector-byte target: first byte picks the sub-target.
//!   0 = frame iterator (all frame decoders incl. ACK, CRYPTO, STREAM, DATAGRAM)
//!   1 = Assembler (CRYPTO / STREAM reassembly)
//!   2 = DATAGRAM receive buffering

use libfuzzer_sys::fuzz_target;
extern crate proto;
use proto::fuzzing::{fuzz_hooks, frames};

fuzz_target!(|data: &[u8]| {
    let Some((sel, rest)) = data.split_first() else {
        return;
    };
    match sel % 3 {
        0 => {
            frames(rest);
        }
        1 => fuzz_hooks::assembler(rest),
        _ => fuzz_hooks::datagrams(rest),
    }
});
