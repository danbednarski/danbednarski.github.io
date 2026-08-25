#!/bin/bash
# Watch the most-recent Day One entry and push it (encrypted) to the worker
# whenever it changes. Idempotent: unchanged content -> no upload.
#
# How "change" is detected: we hash the latest entry's markdown. If the hash
# differs from last run, we re-encrypt and PUT, overwriting journal.enc on the
# worker. This covers both an edit to the current entry and a brand-new entry
# (the new one becomes "latest" and its hash differs).
#
# Secrets come from the macOS Keychain (never stored in this file):
#   security add-generic-password -s journal-passphrase   -a "$USER" -w 'YOUR LONG PASSPHRASE'
#   security add-generic-password -s journal-upload-token -a "$USER" -w 'YOUR UPLOAD TOKEN'
#
# Config: set WORKER_URL to your deployed worker origin.
set -euo pipefail

WORKER_URL="${WORKER_URL:-https://112358132134.xyz}"
DB="$HOME/Library/Group Containers/5U8NS4GX82.dayoneapp2/Data/Documents/DayOne.sqlite"
BIN="${JOURNALCRYPT_BIN:-$HOME/Docs/Code/darighost.github.io/target/release/journalcrypt}"
STATE_DIR="$HOME/.cache/journal-upload"
STATE_FILE="$STATE_DIR/last_hash"

mkdir -p "$STATE_DIR"

[ -f "$DB" ] || { echo "journal db not found: $DB" >&2; exit 1; }
[ -x "$BIN" ] || { echo "journalcrypt binary not found: $BIN (run: cargo build -p journalcrypt --release)" >&2; exit 1; }

PASSPHRASE="$(security find-generic-password -s journal-passphrase -w 2>/dev/null || true)"
TOKEN="$(security find-generic-password -s journal-upload-token -w 2>/dev/null || true)"
[ -n "$PASSPHRASE" ] || { echo "missing Keychain item 'journal-passphrase'" >&2; exit 1; }
[ -n "$TOKEN" ] || { echo "missing Keychain item 'journal-upload-token'" >&2; exit 1; }

# Day One keeps the db in WAL mode while running. Copy db + sidecars to a temp
# dir and read the snapshot read-only, so we never lock or race the live file.
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
cp "$DB" "$TMP/DayOne.sqlite"
[ -f "$DB-wal" ] && cp "$DB-wal" "$TMP/DayOne.sqlite-wal" || true
[ -f "$DB-shm" ] && cp "$DB-shm" "$TMP/DayOne.sqlite-shm" || true

# Most recently *touched* entry (edited OR created). Sorting by the greater of
# modified/creation date means editing an older entry still wins. ZMARKDOWNTEXT
# holds the plaintext markdown.
LATEST="$(sqlite3 "$TMP/DayOne.sqlite" \
  "SELECT COALESCE(ZMARKDOWNTEXT,'') FROM ZENTRY \
   ORDER BY max(COALESCE(ZMODIFIEDDATE,0), COALESCE(ZCREATIONDATE,0)) DESC LIMIT 1;")"

if [ -z "$LATEST" ]; then
  echo "no entries found; nothing to upload" >&2
  exit 0
fi

HASH="$(printf '%s' "$LATEST" | shasum -a 256 | cut -d' ' -f1)"
if [ -f "$STATE_FILE" ] && [ "$(cat "$STATE_FILE")" = "$HASH" ]; then
  exit 0   # unchanged since last upload
fi

# Encrypt and upload (PUT replaces whatever is currently stored).
CIPHERTEXT="$(printf '%s' "$LATEST" | JOURNAL_PASSPHRASE="$PASSPHRASE" "$BIN" encrypt)"

HTTP_CODE="$(printf '%s' "$CIPHERTEXT" | curl -fsS -o /dev/null -w '%{http_code}' \
  -X PUT "$WORKER_URL/journal" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: text/plain" \
  --data-binary @- || true)"

if [ "$HTTP_CODE" = "200" ]; then
  printf '%s' "$HASH" > "$STATE_FILE"
  echo "uploaded latest entry ($(printf '%s' "$LATEST" | wc -c | tr -d ' ') bytes plaintext)"
else
  echo "upload failed (HTTP $HTTP_CODE)" >&2
  exit 1
fi
