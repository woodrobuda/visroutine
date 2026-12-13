// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D13 (GNU gdbm). This module is compiled only with `--features gdbm`.
// It does not interpret KRI-modified headers.

#![allow(unsafe_code)]

use std::path::Path;

use crate::error::{Error, Result};

extern "C" {
    fn vr_gdbm_open(
        path: *const libc::c_char,
        create: libc::c_int,
        out: *mut *mut libc::c_void,
    ) -> libc::c_int;
    fn vr_gdbm_close(db: *mut libc::c_void);
    fn vr_gdbm_store(
        db: *mut libc::c_void,
        k: *const libc::c_void,
        kn: libc::c_int,
        v: *const libc::c_void,
        vn: libc::c_int,
    ) -> libc::c_int;
    fn vr_gdbm_next(
        db: *mut libc::c_void,
        prev: *const libc::c_void,
        prev_n: libc::c_int,
        out: *mut *mut libc::c_void,
        out_n: *mut libc::c_int,
    ) -> libc::c_int;
    fn vr_gdbm_fetch(
        db: *mut libc::c_void,
        k: *const libc::c_void,
        kn: libc::c_int,
        out: *mut *mut libc::c_void,
        out_n: *mut libc::c_int,
    ) -> libc::c_int;
}

pub fn read_all(path: &Path) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let db = open(path, false)?;
    let mut out = Vec::new();
    let mut prev: Option<Vec<u8>> = None;
    loop {
        let next = next_key(db, prev.as_deref())?;
        let Some(key) = next else { break };
        let val = fetch(db, &key)?.unwrap_or_default();
        out.push((key.clone(), val));
        prev = Some(key);
    }
    close(db);
    Ok(out)
}

pub fn create_with(path: &Path, pairs: &[(Vec<u8>, Vec<u8>)]) -> Result<()> {
    let db = open(path, true)?;
    for (k, v) in pairs {
        let rc = unsafe {
            vr_gdbm_store(
                db,
                k.as_ptr() as *const libc::c_void,
                k.len() as libc::c_int,
                v.as_ptr() as *const libc::c_void,
                v.len() as libc::c_int,
            )
        };
        if rc != 0 {
            close(db);
            return Err(Error::new("gdbm_store failed"));
        }
    }
    close(db);
    Ok(())
}

fn open(path: &Path, create: bool) -> Result<*mut libc::c_void> {
    let c = std::ffi::CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| Error::new("path contains an interior nul"))?;
    let mut db: *mut libc::c_void = std::ptr::null_mut();
    let rc = unsafe { vr_gdbm_open(c.as_ptr(), if create { 1 } else { 0 }, &mut db) };
    if rc != 0 || db.is_null() {
        return Err(Error::new(format!(
            "kgdbm_dump: cannot open {} as a standard GNU gdbm file. KRI-modified headers are not documented and are not parsed",
            path.display()
        )));
    }
    Ok(db)
}

fn close(db: *mut libc::c_void) {
    unsafe { vr_gdbm_close(db) }
}

fn next_key(db: *mut libc::c_void, prev: Option<&[u8]>) -> Result<Option<Vec<u8>>> {
    let mut out: *mut libc::c_void = std::ptr::null_mut();
    let mut n: libc::c_int = 0;
    let rc = unsafe {
        match prev {
            None => vr_gdbm_next(db, std::ptr::null(), 0, &mut out, &mut n),
            Some(p) => vr_gdbm_next(
                db,
                p.as_ptr() as *const libc::c_void,
                p.len() as libc::c_int,
                &mut out,
                &mut n,
            ),
        }
    };
    if rc == 0 {
        return Ok(None);
    }
    if rc < 0 || out.is_null() || n < 0 {
        return Err(Error::new(
            "gdbm key walk failed. KRI-modified headers are not documented and are not parsed",
        ));
    }
    let bytes = unsafe { std::slice::from_raw_parts(out as *const u8, n as usize).to_vec() };
    unsafe { libc::free(out) };
    Ok(Some(bytes))
}

fn fetch(db: *mut libc::c_void, key: &[u8]) -> Result<Option<Vec<u8>>> {
    let mut out: *mut libc::c_void = std::ptr::null_mut();
    let mut n: libc::c_int = 0;
    let rc = unsafe {
        vr_gdbm_fetch(
            db,
            key.as_ptr() as *const libc::c_void,
            key.len() as libc::c_int,
            &mut out,
            &mut n,
        )
    };
    if rc == 0 || out.is_null() {
        return Ok(None);
    }
    let bytes = unsafe { std::slice::from_raw_parts(out as *const u8, n as usize).to_vec() };
    unsafe { libc::free(out) };
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_standard_gdbm_and_reject_garbage() {
        let dir = std::env::temp_dir().join(format!("vr-gdbm-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("sample.gdbm");
        let _ = std::fs::remove_file(&path);
        create_with(
            &path,
            &[
                (b"value::".to_vec(), vec![1, 2]),
                (b":date:".to_vec(), b"abc".to_vec()),
            ],
        )
        .unwrap();
        let rows = read_all(&path).unwrap();
        assert_eq!(rows.len(), 2);
        let garbage = dir.join("not-gdbm.bin");
        std::fs::write(
            &garbage,
            b"this is not a gdbm header and must not be parsed",
        )
        .unwrap();
        let err = read_all(&garbage).unwrap_err();
        assert!(err.message.contains("not documented"));
        assert!(err.message.contains("not parsed"));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&garbage);
    }
}
