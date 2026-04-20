use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::ledger::entry::LedgerEntry;
use crate::serialization::ledger_codec::{deserialize_entry, serialize_entry};

const STORAGE_MAGIC_HEADER: &[u8] = b"AJENTIC_LEDGER_V1\n";
const LENGTH_PREFIX_BYTES: usize = 8;
const DEFAULT_LEDGER_PATH: &str = "ajentic.ledger";

pub fn save_ledger(entries: &[LedgerEntry]) -> io::Result<()> {
    save_ledger_at_path(Path::new(DEFAULT_LEDGER_PATH), entries)
}

pub fn load_ledger() -> io::Result<Vec<LedgerEntry>> {
    load_ledger_from_path(Path::new(DEFAULT_LEDGER_PATH))
}

fn save_ledger_at_path(path: &Path, entries: &[LedgerEntry]) -> io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let temporary_path = temporary_ledger_path(path)?;

    let mut payload = Vec::new();
    payload.extend_from_slice(STORAGE_MAGIC_HEADER);

    for entry in entries {
        let serialized_entry = serialize_entry(entry);
        let entry_length = u64::try_from(serialized_entry.len()).map_err(|_| {
            io::Error::new(
                ErrorKind::InvalidInput,
                "serialized ledger entry length exceeds supported storage size",
            )
        })?;

        payload.extend_from_slice(&entry_length.to_be_bytes());
        payload.extend_from_slice(&serialized_entry);
    }

    let write_result = write_and_swap(path, &temporary_path, &payload);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }

    sync_directory(parent)
}

fn load_ledger_from_path(path: &Path) -> io::Result<Vec<LedgerEntry>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    if !bytes.starts_with(STORAGE_MAGIC_HEADER) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "invalid ledger storage header",
        ));
    }

    let mut entries = Vec::new();
    let mut offset = STORAGE_MAGIC_HEADER.len();

    while offset < bytes.len() {
        if bytes.len() - offset < LENGTH_PREFIX_BYTES {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "truncated ledger entry length prefix",
            ));
        }

        let mut length_prefix = [0u8; LENGTH_PREFIX_BYTES];
        length_prefix.copy_from_slice(&bytes[offset..offset + LENGTH_PREFIX_BYTES]);
        let entry_length_u64 = u64::from_be_bytes(length_prefix);
        let entry_length = usize::try_from(entry_length_u64).map_err(|_| {
            io::Error::new(
                ErrorKind::InvalidData,
                "ledger entry length prefix exceeds supported platform size",
            )
        })?;

        offset += LENGTH_PREFIX_BYTES;

        let entry_end = offset.checked_add(entry_length).ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidData,
                "ledger entry length overflow while decoding",
            )
        })?;

        if entry_end > bytes.len() {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "truncated ledger entry payload",
            ));
        }

        let entry_bytes = &bytes[offset..entry_end];
        let entry = deserialize_entry(entry_bytes)
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;

        entries.push(entry);
        offset = entry_end;
    }

    Ok(entries)
}

fn temporary_ledger_path(path: &Path) -> io::Result<PathBuf> {
    let file_name = path.file_name().ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidInput,
            "ledger path must include a file name",
        )
    })?;

    let temp_name = format!(".{}.ajentic.tmp", file_name.to_string_lossy());
    Ok(path.with_file_name(temp_name))
}

fn write_and_swap(path: &Path, temporary_path: &Path, bytes: &[u8]) -> io::Result<()> {
    if temporary_path.exists() {
        fs::remove_file(temporary_path)?;
    }

    let mut temp_file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(temporary_path)?;

    temp_file.write_all(bytes)?;
    temp_file.sync_all()?;
    drop(temp_file);

    fs::rename(temporary_path, path)
}

fn sync_directory(path: &Path) -> io::Result<()> {
    let directory_file = File::open(path)?;
    directory_file.sync_all()
}
