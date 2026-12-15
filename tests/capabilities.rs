// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Julian A. Loy.
//! The description is sound and the README table is generated from it (Y5 A1).
//! Rewrite the table with DISK_ATLAS_UPDATE_CAPABILITIES=1.

use atlas_fs_core::capability::{render_table, sync_block, validate};

#[test]
fn the_capabilities_are_sound_and_the_readme_follows_them() {
    let mut tables = Vec::new();
    for caps in atlas_vmdk::CAPABILITIES {
        assert_eq!(validate(caps), Vec::<String>::new());
        tables.push(render_table(caps));
    }
    let readme = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    sync_block(&readme, "vmdk", &tables.join("\n")).unwrap();
}
