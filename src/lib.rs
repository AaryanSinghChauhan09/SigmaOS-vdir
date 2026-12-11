//! vdir — list directory contents (long format variant of ls).
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub mode: u32,
    pub mtime: i64,
}

pub fn list_dir(path: &str) -> io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    for e in fs::read_dir(path)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        let md = fs::symlink_metadata(e.path())?;
        let ft = md.file_type();
        out.push(Entry {
            name,
            is_dir: ft.is_dir(),
            is_symlink: ft.is_symlink(),
            size: md.len(),
            mode: md.permissions().mode(),
            mtime: md.mtime(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub fn format_long(e: &Entry) -> String {
    let kind = if e.is_dir {
        'd'
    } else if e.is_symlink {
        'l'
    } else {
        '-'
    };
    let mut perms = String::new();
    perms.push(kind);
    let trip = [
        (0o400, 0o200, 0o100, 'r', 'w', 'x'),
        (0o040, 0o020, 0o010, 'r', 'w', 'x'),
        (0o004, 0o002, 0o001, 'r', 'w', 'x'),
    ];
    for (r, w, x, rc, wc, xc) in trip {
        perms.push(if e.mode & r != 0 { rc } else { '-' });
        perms.push(if e.mode & w != 0 { wc } else { '-' });
        perms.push(if e.mode & x != 0 { xc } else { '-' });
    }
    format!("{perms} {:>8} {:>6} {:>6}", e.size, 0, 0)
}
