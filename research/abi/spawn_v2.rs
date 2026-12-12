// SPDX-License-Identifier: MIT
// The PoC's dependency search and argv feed today's two-step process ABI.
use ckb_std::{ckb_types::core::ScriptHashType, error::SysError, high_level::look_for_dep_with_hash2};
use ckb_std_current::{
    ckb_constants::Source,
    syscalls::{self, SpawnArgs},
};
use core::ffi::CStr;

pub fn spawn_cell(
    code_hash: &[u8],
    kind: ScriptHashType,
    args: &[&CStr],
    memory: u64,
    content: &mut [u8],
) -> Result<i8, SysError> {
    if memory != 8 || !content.is_empty() || args.len() != 2 {
        return Err(SysError::Encoding);
    }
    let index = look_for_dep_with_hash2(code_hash, kind)?;
    let argv = [args[0].as_ptr().cast::<i8>(), args[1].as_ptr().cast::<i8>()];
    let mut pid = 0;
    let mut call = SpawnArgs { argc: 2, argv: argv.as_ptr(), process_id: &mut pid, inherited_fds: core::ptr::null() };
    let child = syscalls::spawn(index, Source::CellDep, 0, 0, &mut call).map_err(|_| SysError::Encoding)?;
    syscalls::wait(child).map_err(|_| SysError::Encoding)
}
