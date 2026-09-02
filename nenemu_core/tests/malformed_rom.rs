use nenemu_core::rom::Cart;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn ines(prg_banks: u8, chr_banks: u8, flags6: u8, tail: usize) -> Vec<u8> {
    let mut b = vec![0x4e, 0x45, 0x53, 0x1a]; // "NES\x1a"
    b.push(prg_banks);
    b.push(chr_banks);
    b.push(flags6);
    b.resize(16 + tail, 0); // 16-byte header + `tail` bytes of body
    b
}

fn assert_no_panic(name: &str, rom: Vec<u8>) {
    let r = catch_unwind(AssertUnwindSafe(|| Cart::from_bytes(&rom)));
    assert!(
        r.is_ok(),
        "{name}: Cart::from_bytes must not panic on a truncated ROM"
    );
}

#[test]
fn oversized_prg_does_not_panic() {
    // 255*16KB of PRG claimed, only 4 bytes of body.
    assert_no_panic("oversized_prg", ines(255, 255, 0, 4));
}

#[test]
fn oversized_chr_does_not_panic() {
    // 1 PRG bank present, but CHR claims 255*8KB with no CHR bytes.
    assert_no_panic("oversized_chr", ines(1, 255, 0, 16 * 1024));
}

#[test]
fn trainer_flag_with_truncated_body_does_not_panic() {
    // flags6 bit 2 sets the 512-byte trainer, pushing rom_start past the body.
    assert_no_panic("trainer_truncated", ines(2, 1, 0x04, 8));
}

#[test]
fn empty_after_header_does_not_panic() {
    assert_no_panic("empty_body", ines(4, 4, 0, 0));
}
