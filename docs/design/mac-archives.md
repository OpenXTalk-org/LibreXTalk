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

## Sources

CiderPress II's format notes (Apache-2.0, commit 3134148d) for MacBinary, AppleSingle, resource forks, HFS, DiskCopy 4.2, and StuffIt; RFC 1741 for BinHex 4.0.
Never The Unarchiver (XADMaster, LGPL), hfsutils (GPL), or other copyleft readers (CLAUDE.md 4).

## Steps

1. Built (MAF-1 to MAF-9): MacBinary, BinHex, AppleSingle and AppleDouble, resource forks, opening the stack inside.
2. Built (MAF-10 to MAF-13): DiskCopy 4.2, partition maps, and HFS volumes, every file with its path. Later: MFS, HFS+, and opening a stack other than the first by its path on the disk.
3. StuffIt 1.5 archives (`SIT!`), methods 0 (none), 1 (RLE90), 2 (LZC), 3 (Huffman), and 13 (LZ+Huffman) as CiderPress II documents and decodes them; 15 (Arsenic) and StuffIt 5 are noted as not supported.
