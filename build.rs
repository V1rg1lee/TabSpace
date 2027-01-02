//! Puts the logo into `tabspace.exe`, and makes the programs load the libraries of Windows from Windows only.
//!
//! The linker accepts a compiled resource file (`.res`), whose format is simple enough to be written here: no resource
//! compiler to find, no dependency to add.

use std::path::Path;
use std::{env, fs, io};

const LOGO: &str = "assets/tabspace.ico";
/// Resource types of Windows.
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
/// Number of the logo, also used by `platform/icon`.
const LOGO_ID: u16 = 1;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={LOGO}");
    let out = env::var("OUT_DIR").map_err(io::Error::other)?;
    let res = Path::new(&out).join("tabspace.res");
    let compiled = compile(&fs::read(LOGO)?).ok_or_else(|| io::Error::other(format!("{LOGO} is not a valid icon")))?;
    fs::write(&res, compiled)?;
    println!("cargo:rustc-link-arg-bin=tabspace={}", res.display());
    // LOAD_LIBRARY_SEARCH_SYSTEM32. Without it Windows looks first in the folder of the program, which may be the one of the
    // downloads: a library left there by a site would run with TabSpace.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    Ok(())
}

/// Turns an `.ico` file into a `.res` file: one resource per picture, then the list of pictures.
fn compile(ico: &[u8]) -> Option<Vec<u8>> {
    let (head, rest) = ico.split_at_checked(6)?;
    let count = u16::from_le_bytes([head[4], head[5]]);
    if head[..4] != [0, 0, 1, 0] || count == 0 {
        return None;
    }
    // An empty resource tells the linker that the file is a 32-bit `.res`.
    let mut res = Vec::new();
    add(&mut res, 0, 0, &[]);
    let mut list = head.to_vec();
    for (id, entry) in (1..=count).zip(rest.as_chunks::<16>().0) {
        let number = |at: usize| Some(u32::from_le_bytes(entry.get(at..at + 4)?.try_into().ok()?) as usize);
        let (size, offset) = (number(8)?, number(12)?);
        add(&mut res, RT_ICON, id, ico.get(offset..offset.checked_add(size)?)?);
        // Same entry as in the file, with the number of the resource instead of the offset.
        list.extend(&entry[..12]);
        list.extend(id.to_le_bytes());
    }
    if list.len() != 6 + 14 * usize::from(count) {
        return None;
    }
    add(&mut res, RT_GROUP_ICON, LOGO_ID, &list);
    Some(res)
}

/// Adds a resource: header of 32 bytes, then the data, padded to 4 bytes.
fn add(res: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    /// Can be moved, shared and discarded by Windows: the usual flags of an icon.
    const FLAGS: u16 = 0x1030;
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    // 0xffff announces a number instead of a name.
    for n in [0xffff, kind, 0xffff, id] {
        res.extend(n.to_le_bytes());
    }
    // Version of the data, flags, neutral language, version, characteristics.
    res.extend(0u32.to_le_bytes());
    res.extend(if kind == 0 { 0 } else { FLAGS }.to_le_bytes());
    res.extend(0u16.to_le_bytes());
    res.extend([0; 8]);
    res.extend(data);
    res.resize(res.len().next_multiple_of(4), 0);
}
