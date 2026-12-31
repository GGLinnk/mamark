/// The committed image, relative to the root of a checkout.
pub const FIXTURE: [&str; 3] = ["tests", "fixtures", "synthetic.png"];
pub const WIDTH: u32 = 512;
pub const HEIGHT: u32 = 384;
/// Side of a square of the checkerboard.
pub const TILE: u32 = 32;
/// Colours of the checkerboard.
pub const COLOURS: u32 = 2;
/// Their RGB triples.
pub const PALETTE: [u8; 6] = [180, 200, 220, 220, 200, 180];
/// Keyword of the text chunk that marking must strip.
pub const COMMENT_KEYWORD: &str = "Comment";
/// Text of that chunk.
pub const COMMENT: &str = "synthetic-test-metadata";
