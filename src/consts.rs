pub const DEFAULT_DATA_LOCATION: &str = "crypt";
pub const DEFAULT_SAVE_NAME: &str = "save";
pub const TEMP_FILE_EXTENSION: &str = "crypt.tmp";
pub const FILE_EXTENSION: &str = "crypt";

// --- SAVE HEADER ---
pub const FILE_VERSION: [u8; 4] = *b"0001";
pub const MAGIC: [u8; 4] = *b"\xC7YPT";
