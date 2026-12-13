/* Copyright 2026 Roy Woods */
/* SPDX-License-Identifier: Apache-2.0 */
/* Track: public (clean-room, from manuals) */
/* Sources: D2, D7 s7.2, D8 s8.2, D13. Calls the public GNU gdbm API only.
   KRI-modified headers are not parsed; gdbm_open fails on them. */

#include <gdbm.h>
#include <stdlib.h>

int vr_gdbm_open(const char *path, int create, void **out) {
    GDBM_FILE db = gdbm_open(path, 512, create ? GDBM_NEWDB : GDBM_READER, 0666, NULL);
    if (!db) {
        *out = NULL;
        return -1;
    }
    *out = (void *)db;
    return 0;
}

void vr_gdbm_close(void *db) {
    if (db) {
        gdbm_close((GDBM_FILE)db);
    }
}

int vr_gdbm_store(void *db, const void *k, int kn, const void *v, int vn) {
    datum key;
    datum val;
    key.dptr = (char *)k;
    key.dsize = kn;
    val.dptr = (char *)v;
    val.dsize = vn;
    return gdbm_store((GDBM_FILE)db, key, val, GDBM_REPLACE);
}

int vr_gdbm_next(void *db, const void *prev, int prev_n, void **out, int *out_n) {
    datum next;
    if (prev == NULL) {
        next = gdbm_firstkey((GDBM_FILE)db);
    } else {
        datum key;
        key.dptr = (char *)prev;
        key.dsize = prev_n;
        next = gdbm_nextkey((GDBM_FILE)db, key);
    }
    if (next.dptr == NULL) {
        *out = NULL;
        *out_n = 0;
        return 0;
    }
    *out = next.dptr;
    *out_n = next.dsize;
    return 1;
}

int vr_gdbm_fetch(void *db, const void *k, int kn, void **out, int *out_n) {
    datum key;
    datum val;
    key.dptr = (char *)k;
    key.dsize = kn;
    val = gdbm_fetch((GDBM_FILE)db, key);
    if (val.dptr == NULL) {
        *out = NULL;
        *out_n = 0;
        return 0;
    }
    *out = val.dptr;
    *out_n = val.dsize;
    return 1;
}
