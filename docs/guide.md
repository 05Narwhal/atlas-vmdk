## Opening an image

[`open`] takes the path of a `.vmdk` file and returns the disk inside it as a [`BlockSource`](atlas_fs_core::io::block::BlockSource). The file may be a sparse image, or a small text *descriptor* that names the files holding the data.

```rust,no_run
use std::path::Path;

use atlas_fs_core::io::block::BlockSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let disk = atlas_vmdk::open(Path::new("machine.vmdk"))?;
let mut first_sector = vec![0u8; 512];
disk.read_at(0, &mut first_sector)?;
println!("{} bytes of disk", disk.len());
# Ok(())
# }
```

The disk usually holds a partition table. Read it with the `atlas-partition` crate.

### Which kinds are read

| `createType` family | Read |
|---|---|
| Monolithic sparse (one file) | yes |
| Stream-optimized (compressed, as in OVA exports) | yes |
| Descriptor with flat extents, split or not | yes |
| Descriptor with sparse extents, split or not | yes |
| VMFS flat | yes |
| Snapshot or linked clone (has a parent) | no |
| VMFS sparse, SESparse, vSAN sparse, `COWD` | no |
| Raw device mappings | no |

Grains that were never written read as zeros. A compressed grain is inflated when it is first read.

## Descriptor files and extents

A descriptor lists extents, laid end to end. [`open`] looks for each extent file in the descriptor's own folder. An extent name must be a plain file name: a name with a path separator, `:` or `..` is refused, so an image cannot make the reader open a file elsewhere.

To read an image whose files are not on disk under their names (inside an archive, for example), use [`VmdkSource::new`] with your own resolver. It is called with each extent's file name.

```rust,no_run
use std::path::Path;
use std::sync::Arc;

use atlas_fs_core::io::block::BlockSource;
use atlas_fs_core::io::file::FileSource;
use atlas_vmdk::VmdkSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let descriptor = Arc::new(FileSource::open(Path::new("machine.vmdk"))?);
let disk = VmdkSource::new(descriptor, &|name| {
    let extent = FileSource::open(&Path::new("extents").join(name))?;
    Ok(Arc::new(extent) as Arc<dyn BlockSource>)
})?;
println!("{} bytes of disk", disk.len());
# Ok(())
# }
```

## What is refused, and limits

An image with a parent (a snapshot or linked clone) is `Unsupported`, and the error names the parent. The unsupported kinds in the table above are `Unsupported` too.

| Limit | Value |
|---|---|
| Extents in a descriptor | 128 |
| Descriptor size | 1 MiB |
| Grain size | 2 MiB, a power of two |
| Grain directory | 64 MiB |

A structure that points outside its file, or a compressed grain that does not match, is a `Corrupt` error.

- **Read only.** Nothing in this crate writes to an image.
- **Not read:** the unclean-shutdown flag and the redundant grain directory.
- **Testing.** Monolithic sparse and stream-optimized images made by `qemu-img`, with a FAT volume inside, have been compared with the original data. Descriptor-based images are tested on files built by the crate's own tests only.
- **No `unsafe`.** Every length, offset and count is checked before use.
- **Fuzzed.** A `cargo-fuzz` target in `fuzz/` runs the parser on arbitrary bytes.

[`CAPABILITIES`] is the same information as data.
