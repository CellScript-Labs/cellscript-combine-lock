// SPDX-License-Identifier: MIT
//! Independent encodings of the fixed Molecule tables in the upstream schema.

fn u32_le(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap().to_le_bytes()
}
pub fn bytes(data: &[u8]) -> Vec<u8> {
    [u32_le(data.len()).as_slice(), data].concat()
}
pub fn table(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut offset = 4 + 4 * fields.len();
    let mut out = u32_le(offset + fields.iter().map(Vec::len).sum::<usize>()).to_vec();
    for field in fields {
        out.extend(u32_le(offset));
        offset += field.len();
    }
    out.extend(fields.concat());
    out
}
fn vector(data: &[Vec<u8>]) -> Vec<u8> {
    table(&data.iter().map(|item| bytes(item)).collect::<Vec<_>>())
}
pub fn child(hash: &[u8], kind: u8, args: &[u8]) -> Vec<u8> {
    assert_eq!(hash.len(), 32);
    table(&[hash.to_vec(), vec![kind], bytes(args)])
}
pub fn config(children: &[Vec<u8>], routes: &[Vec<u8>]) -> Vec<u8> {
    table(&[table(children), vector(routes)])
}
pub fn payload(config: &[u8], route: u16, supplied: &[Vec<u8>]) -> Vec<u8> {
    table(&[route.to_le_bytes().to_vec(), vector(supplied), config.to_vec()])
}
pub fn witness(payload: &[u8]) -> Vec<u8> {
    table(&[bytes(payload), vec![], vec![]])
}
