# Classic Mac files, disk images, and archives (MAF)

Maintainer, 2026-12-22: "do HyperCard stack import from .img or sit and other classic compression and disk images".
Old HyperCard stacks mostly survive wrapped: in MacBinary or BinHex from bulletin boards and FTP sites, on floppy and CD images, in StuffIt archives, often one inside another (`.sit.hqx`).
The crate `xt-macfile` takes such bytes and gives back the Mac files inside; `xt-stackfile` opens the first HyperCard stack among them.
It has no dependencies and touches no files, so it runs in the web page too.

## Rules

- MAF-1: `xt_macfile::unwrap(bytes)` gives the Mac files a wrapper holds, each with its name (MacRoman bytes, folders joined with `:`), type, creator, data fork, and resource fork, or `None` when the bytes are no wrapper it knows.
- MAF-2: what can't be read becomes a note, never silence: a damaged part, an unsupported method, other files that aren't stacks.
- MAF-3: a wrapper inside a wrapper is unwrapped too, up to eight deep.
- MAF-4: MacBinary I, II, and III; recognized by the III signature, the II CRC, or (I) the zero bytes the standard requires and forks that fit the file. `to_macbinary` writes a MacBinary II file.
- MAF-5: AppleSingle and AppleDouble, versions 1 and 2 (entries 1, 2, 3, and 9). An AppleDouble `._` file alone holds no data fork, so opening one still says to open the file it belongs to.
- MAF-6: BinHex 4.0, found by its line "(This file must be converted with BinHex 4.0)" in the first 8 KB; each part's CRC is checked and a damaged file is refused with a note.
- MAF-7: a resource fork's resources by type, id, name, and data (`xt_macfile::resource`).
- MAF-8: opening a wrapped file opens its first HyperCard stack (type `STAK`, or a data fork that reads as one), named for its Mac file; `the result` names the other stacks and files.
- MAF-9: the stack's resources are listed in `the result` until they are imported (mhc-import step 4: icons, sounds, palettes).
- MAF-10: a DiskCopy 4.2 image (`.image`, `.img`, `.dc42`): its 84-byte header (private word 0x0100) is checked before a bare volume's signature; its tags are ignored.
- MAF-11: a disk with an Apple partition map (hard disks, CD-ROMs): each `Apple_HFS` partition is read, its blocks counted in 512 bytes.
- MAF-12: an HFS volume: every file in the catalog's leaf chain, with its path from the volume's name (`Disk:Stacks:Home`), type, creator, and both forks, extents past the third from the extents overflow file.
- MAF-13: MFS (the first Mac file system, on 400 KB disks) and HFS+ volumes are named in a note as not read yet.
- MAF-14: a StuffIt 1.5 archive ("SIT!" with "rLau" at byte 10): each file with its folders (entries 32 and 33 around them), type, creator, and both forks, each fork checked with its CRC-16/ARC.
- MAF-15: methods 0 (stored), 1 (RLE90), 2 (LZC), and 3 (PackIt's Huffman code) are read; a fork that fails its check, or uses another method, is left empty with a note naming the file.
- MAF-16: LZC is Unix `compress` 4.0's LZW in block mode with 14-bit codes and no 3-byte header, its codes read in groups of eight as `compress` reads them, so a group ends early when the width grows or the table is cleared; tested against `compress -b 14` output (macOS 15, 2026-12-22).
- MAF-17: methods 13 (LZ+Huffman) and 15 (Arsenic), encrypted forks, and StuffIt 5 archives are named in notes as not supported yet. Every published description of 13 and 15 comes from The Unarchiver (LGPL), and CiderPress II's method 13 tables are copied from it, so neither is read for this project; they wait for a description we may use, or for observation of StuffIt itself.
- MAF-18 (maintainer, 2026-12-22): a host that may run programs hands such an archive (at any depth, as a `.sit.hqx`) to `unar` if the user has installed it, as a separate program, the way HyperZebra runs StuffIt Expander; libreXTalk never bundles or links it (it is LGPL).
  Only its documented options are used (`-q -D -f -k visible -o`); `-k visible` writes each resource fork, type, and creator as a `<file>.rsrc` AppleDouble file, which MAF-5 reads.
  The code is `crates/xt-stackfile/src/outside.rs`, behind the `outside-tool` feature, which only hosts that may run programs turn on.
  The CLI opens what unar wrote directly; the native app answers the page's `readStack` request (used where `read` was, for opening a stack) with the first stack inside as an AppleSingle file, which the page's importer opens (2026-12-22, maintainer: "make the native app and web page use unar too").
  A page in an ordinary browser can't run programs, so there the archive opens as far as MAF-17 allows, with notes, until the optional module of MAF-19.
  Without unar, the file opens the same way.
  Searched first (2026-12-22): no permissively licensed, independently written description or decoder exists; stuffit-rs (MIT OR Apache-2.0) credits its method 13 tables and StuffIt 5 layout to XADMaster files, 7-Zip doesn't read StuffIt, and libarchive only has a proposal.
  On the maintainer's HC Stuff folder, all 48 archives that hold a HyperCard 2.x stack and need it now open; the other 20 hold no stack (programs, XCMDs) or a 1.x one.
- MAF-19 (planned, maintainer, 2026-12-22): installed tools stay the first choice for decompression; a standalone may also include an optional decompression module, for systems with no extractor that keeps resource forks.
  That module may be LGPL (built on stuffit-rs, whose method 13 and StuffIt 5 parts come from XADMaster), so it is kept separate and replaceable as LGPL asks: a helper program beside a native standalone, a separately loaded `.wasm` module in a web one, shipped with its license and source, never in xt-core or linked into the engine; the standalone builder offers it as a switch, off by default.
  It is the one exception to permissive-only dependencies (CLAUDE.md 4 rule 7), and its code is used through its public interface only, never read.

## Sources

CiderPress II's format notes (Apache-2.0, commit 3134148d) for MacBinary, AppleSingle, resource forks, HFS, DiskCopy 4.2, and StuffIt; RFC 1741 for BinHex 4.0.
Never The Unarchiver (XADMaster, LGPL), hfsutils (GPL), or other copyleft readers (CLAUDE.md 4).

## Steps

1. Built (MAF-1 to MAF-9): MacBinary, BinHex, AppleSingle and AppleDouble, resource forks, opening the stack inside.
2. Built (MAF-10 to MAF-13): DiskCopy 4.2, partition maps, and HFS volumes, every file with its path. Later: MFS, HFS+, and opening a stack other than the first by its path on the disk.
3. Built (MAF-14 to MAF-17): StuffIt 1.5 archives with methods 0 to 3. Later: methods 13 and 15 and StuffIt 5, from a source we may use (see MAF-17); self-extracting `.sea` files.

## Real files

The maintainer's "HC Stuff" folder (2026-12-22, `XT_MAC_FILES=folder cargo test -p xt-macfile real_files -- --nocapture`): 79 wrapped files, 45 BinHex, 31 StuffIt, 3 disk images.
Every BinHex file decodes with its checks; the three disk images and eight StuffIt archives open whole, and their stacks open in the engine (`XT_MHC_STACKS`, which now unwraps too), apart from HyperCard 1.x stacks.
Most StuffIt archives need what isn't read: 47 entries use method 13, and 20 archives are StuffIt 5.
So methods 13 and 15 and StuffIt 5 are the next step that matters, once there is a source we may use (MAF-17); until then the user's own unar opens them (MAF-18).

- MAF-20 (2026-12-24): a HyperCard stack opened from a disk by a host that has paths (`xt`) gets its resource fork from beside it: in the file itself on macOS (`name/..namedfork/rsrc`), or in the AppleDouble file an extractor or a copy to another disk wrote (`._name`, or `name.rsrc`); its icons, sounds, pictures, and AddColor colors then come with it. Before this only wrapped files (MacBinary, BinHex, AppleSingle, archives) brought theirs. A page in a browser gets one file and no fork.
- MAF-21 (2026-12-24): a ProDOS disk image opens like a Mac disk: a `.po` image (the disk's blocks in order) or a `.2mg` image of one, told apart by its volume directory in block 2 (no block before it, a volume header, 39-byte entries 13 to a block).
  Every file comes with the volume's and folders' names before its own, joined with `:`; files with two forks (GS/OS's extended files) give both, so a HyperCard IIGS stack comes with its resource fork; a hole in a file reads as zeros; a directory chain that loops is refused.
  Names get their lower-case letters back from GS/OS's mask (bit 14 the first letter, little-endian; at 0x1C of a file's entry, 0x16 of the volume header; checked on the HyperTalk Help disk, which reads "HyperTalkHelp").
  A file is typed as the Mac types ProDOS files: `p`, the ProDOS type, the auxiliary type, creator `pdos` (a HyperCard IIGS stack is `p` $55 $0001).
  From Apple's ProDOS 8 Technical Reference Manual and the GS/OS Reference (docs only); disks in DOS 3.3 sector order (`.do`, most `.dsk` of 140K) aren't read yet.