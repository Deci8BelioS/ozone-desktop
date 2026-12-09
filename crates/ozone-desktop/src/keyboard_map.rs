//! Existing LED map from Message/GK/KeyboardIDMapping.xml.
//! Entries follow the physical rows in keyboard_view, including gaps.
//! Values are the original matrix row times 18 plus matrix column.

use crate::keyboard_view::Layout;

const GAP: u8 = u8::MAX;
const ISO_LED_SLOTS: &[&[u8]] = &[
    &[
        1, GAP, 2, 3, 4, 5, GAP, 6, 7, 8, 9, GAP, 10, 11, 12, 13, GAP, 112, 113, 115,
    ],
    &[
        19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 103, GAP, 116, 117, 118,
    ],
    &[
        37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 85, GAP, 119, 120, 121,
    ],
    &[55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 110, 85],
    &[
        73, 111, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, GAP, 101,
    ],
    &[91, 92, 93, 94, 95, 96, 97, 98, GAP, 99, 100, 102],
];

pub fn led(layout: Layout, row: usize, position: usize) -> Option<usize> {
    if layout == Layout::UsAnsi && (row, position) == (2, 13) {
        return Some(3 * 18 + 13);
    }
    let slot = *ISO_LED_SLOTS.get(row)?.get(position)?;
    (slot != GAP).then_some(usize::from(slot))
}
