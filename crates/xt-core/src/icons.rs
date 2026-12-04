//! The built-in icons (ICN-2): tool icons from the MetaCard IDE, under the
//! ids they have there. Their license is in `icons/LICENSE.txt`, and must stay
//! with them.

const FIRST: i64 = 301;

const ICONS: [&[u8]; 34] = [
    include_bytes!("icons/301.png"),
    include_bytes!("icons/302.png"),
    include_bytes!("icons/303.png"),
    include_bytes!("icons/304.png"),
    include_bytes!("icons/305.png"),
    include_bytes!("icons/306.png"),
    include_bytes!("icons/307.png"),
    include_bytes!("icons/308.png"),
    include_bytes!("icons/309.png"),
    include_bytes!("icons/310.png"),
    include_bytes!("icons/311.png"),
    include_bytes!("icons/312.png"),
    include_bytes!("icons/313.png"),
    include_bytes!("icons/314.png"),
    include_bytes!("icons/315.png"),
    include_bytes!("icons/316.png"),
    include_bytes!("icons/317.png"),
    include_bytes!("icons/318.png"),
    include_bytes!("icons/319.png"),
    include_bytes!("icons/320.png"),
    include_bytes!("icons/321.png"),
    include_bytes!("icons/322.png"),
    include_bytes!("icons/323.png"),
    include_bytes!("icons/324.png"),
    include_bytes!("icons/325.png"),
    include_bytes!("icons/326.png"),
    include_bytes!("icons/327.png"),
    include_bytes!("icons/328.png"),
    include_bytes!("icons/329.png"),
    include_bytes!("icons/330.png"),
    include_bytes!("icons/331.png"),
    include_bytes!("icons/332.png"),
    include_bytes!("icons/333.png"),
    include_bytes!("icons/334.png"),
];

/// The built-in icon with this id, as a PNG file.
pub fn built_in(id: i64) -> Option<&'static [u8]> {
    let index = usize::try_from(id - FIRST).ok()?;
    ICONS.get(index).copied()
}
