// SPDX-License-Identifier: MIT
use cellscript::package::frozen_interface::{EntrySelection, compile_module, compile_ordinary_module};
use std::{fs, path::Path};

fn build(package: &Path, entry: EntrySelection, destination: &str) {
    let path = package.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, _, _, _] = independent.bundle();
    assert_eq!(module.artifact(), elf);
    assert_eq!(cellscript::proof_plan::soundness::check_metadata(module.metadata(), true).issue_count, 0);
    fs::write(destination, elf).unwrap();
}

fn main() {
    let package = Path::new("target/admission-review/combine");
    fs::create_dir_all(package.join("src")).unwrap();
    for file in ["src/main.cell", "Cell.toml", "Cell.lock"] {
        fs::copy(Path::new("combine").join(file), package.join(file)).unwrap();
    }
    build(package, EntrySelection::Lock("unlock".into()), "target/artifacts/combine.elf");
}
