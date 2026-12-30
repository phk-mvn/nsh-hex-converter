pub mod diff;
pub mod hexdump;
pub mod pattern;

pub use diff::{ByteDiff, diff_bytes};
pub use hexdump::{HexDumpLine, HexDumpOptions, hexdump, hexdump_lines, undump};
pub use pattern::find_pattern;