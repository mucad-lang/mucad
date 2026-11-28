#!/bin/bash
# Copyright © 2026 The µcad authors <info@mucad.org>
# SPDX-License-Identifier: AGPL-3.0-or-later

# Upload the docs, which `scripts/build_docs.sh` builds, by default from `target/docs`, to
# docs.mucad.org.
#
# The uploaded versions, e.g. `v0.6.3`, and `latest` replace the ones on the server, so that no
# files of an older build remain, e.g. in `latest` of the previous release. Other versions on
# the server stay.
#
# Usage: scripts/upload_docs.sh [--dry-run|-d] [DEST_DIR]
#
# Needs the FTP_USER, FTP_PW, FTP_HOST and FTP_PORT in `scripts/.env`, zip, lftp and sshpass.

set -euo pipefail

DRY_RUN=""
DEST_DIR=""
for arg in "$@"; do
    case "$arg" in
        --dry-run|-d)
            DRY_RUN=1
            echo "DRY-RUN MODE - No files will be uploaded"
            echo ""
            ;;
        -*) echo "❌ ERROR: Unknown option $arg" >&2; exit 1 ;;
        *) DEST_DIR="$arg" ;;
    esac
done

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
PROJECT_ROOT=$(cd "$SCRIPT_DIR/.." && pwd)
DEST_DIR="${DEST_DIR:-$PROJECT_ROOT/target/docs}"
FTP_REMOTE_PATH="${FTP_REMOTE_PATH:-/docs.mucad.org/httpdocs}"

# Load .env file
if [ -f "$SCRIPT_DIR/.env" ]; then
    # shellcheck disable=SC2046
    export $(grep -v '^#' "$SCRIPT_DIR/.env" | xargs)
else
    echo "❌ ERROR: $SCRIPT_DIR/.env file not found!" >&2
    exit 1
fi

if [ ! -d "$DEST_DIR" ]; then
    echo "❌ ERROR: Local destination directory '$DEST_DIR' does not exist." >&2
    exit 1
fi
if [ -z "${FTP_PW:-}" ]; then
    echo "❌ ERROR: \$FTP_PW environment variable is not set." >&2
    exit 1
fi
if ! command -v sshpass &> /dev/null; then
    echo "❌ ERROR: 'sshpass' utility is not installed on this system." >&2
    exit 1
fi

# The uploaded folders, which replace the ones on the server: the versions and `latest`.
FOLDERS=()
for dir in "$DEST_DIR"/*/; do
    name=$(basename "$dir")
    case "$name" in
        v[0-9]*|latest) FOLDERS+=("$name") ;;
    esac
done
echo "📚 Uploading ${FOLDERS[*]:-no versions} and the landing page from $DEST_DIR"

# 1. Archive the docs, outside of them
ZIP_DIR=$(mktemp -d)
trap 'rm -rf "$ZIP_DIR"' EXIT
ZIP_FILE="docs.zip"
echo "📦 Packing $DEST_DIR into $ZIP_FILE..."
(cd "$DEST_DIR" && zip -q -r "$ZIP_DIR/$ZIP_FILE" .)

if [ -n "$DRY_RUN" ]; then
    echo "🔍 [DRY RUN] Would upload $ZIP_FILE to $FTP_REMOTE_PATH, replace ${FOLDERS[*]:-nothing} and extract it."
    exit 0
fi

# 2. Upload the archive
echo "🚀 Uploading $ZIP_FILE..."
lftp -e "set ftp:ssl-force true; put -O '$FTP_REMOTE_PATH' '$ZIP_DIR/$ZIP_FILE'; quit" \
    "sftp://$FTP_USER:$FTP_PW@$FTP_HOST:$FTP_PORT"

# 3. Replace the uploaded folders and extract the archive on the server
echo "🔓 Extracting $ZIP_FILE on the server..."
export SSHPASS="$FTP_PW"
sshpass -e ssh -o StrictHostKeyChecking=no -p "$FTP_PORT" "$FTP_USER@$FTP_HOST" \
    "cd '$FTP_REMOTE_PATH' && rm -rf ${FOLDERS[*]:-} && unzip -q -o '$ZIP_FILE' && rm '$ZIP_FILE'"
unset SSHPASS

echo -e "\n🎉 The docs are uploaded and extracted!"
