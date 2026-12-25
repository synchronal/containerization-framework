//! `EXT4`, the namespace for most `ContainerizationEXT4` types. The options
//! structs for `EXT4Reader.readFile` and `Formatter`'s methods are in
//! [`ext4_reader`] and [`formatter`].

mod error;
pub mod ext4_reader;
mod extended_attribute;
mod file_mode_flag;
pub mod file_xattrs_state;
pub mod formatter;
mod inode;
pub mod journal_config;
mod path_io_error;
mod super_block;

pub use self::error::Error;
pub use self::ext4_reader::EXT4Reader;
pub use self::extended_attribute::ExtendedAttribute;
pub use self::file_mode_flag::FileModeFlag;
pub use self::file_xattrs_state::FileXattrsState;
pub use self::formatter::Formatter;
pub use self::inode::Inode;
pub use self::inode::InodeNumber;
pub use self::journal_config::JournalConfig;
pub use self::path_io_error::PathIOError;
pub use self::super_block::SuperBlock;

/// `EXT4.SuperBlockMagic`.
pub const SUPER_BLOCK_MAGIC: u16 = 0xef53;
