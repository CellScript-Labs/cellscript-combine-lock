// SPDX-License-Identifier: MIT
//! Translate four fixed-width hex parameters into the PoC's two argv strings.
//! The parent validates policy, selects the dependency and bounds both byte ranges.
#![no_std]
#![no_main]

use alloc::{format, vec};
use ckb_std::{
    ckb_constants::Source,
    env,
    error::SysError,
    syscalls::{self, SpawnArgs},
};

ckb_std::entry!(main);
ckb_std::default_alloc!();

fn main() -> i8 {
    invoke().unwrap_or(1)
}

fn word(bytes: &[u8]) -> Option<usize> {
    let mut value = 0usize;
    for b in bytes {
        value = value * 16
            + match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return None,
            } as usize;
    }
    Some(value)
}

fn invoke() -> Option<i8> {
    let [dep, start, count, location] = env::argv() else { return None };
    let fields = [dep.to_bytes(), start.to_bytes(), count.to_bytes(), location.to_bytes()];
    if fields.map(|s| s.len()) != [8, 8, 8, 16] {
        return None;
    }
    let index = word(fields[0])?;
    let offset = word(fields[1])?;
    let size = word(fields[2])?;
    let inner = word(&fields[3][..8])?;
    let length = word(&fields[3][8..])?;
    if size > 65_536 {
        return None;
    }
    let mut raw = vec![0; size];
    if size != 0 {
        match syscalls::load_witness(&mut raw, offset, 0, Source::GroupInput) {
            Ok(n) | Err(SysError::LengthNotEnough(n)) if n >= size => {}
            _ => return None,
        }
    }
    let mut hex = vec![0; size * 2 + 1];
    const DIGITS: &[u8] = b"0123456789abcdef";
    for (i, byte) in raw.into_iter().enumerate() {
        hex[2 * i] = DIGITS[(byte >> 4) as usize];
        hex[2 * i + 1] = DIGITS[(byte & 15) as usize];
    }
    let cursor = format!("{inner:x}:{length:x}\0");
    let args = [hex.as_ptr().cast::<i8>(), cursor.as_ptr().cast::<i8>()];
    let mut pid = 0;
    let mut descriptor = SpawnArgs { argc: 2, argv: args.as_ptr(), process_id: &mut pid, inherited_fds: core::ptr::null() };
    let child = syscalls::spawn(index, Source::CellDep, 0, 0, &mut descriptor).ok()?;
    syscalls::wait(child).ok()
}
