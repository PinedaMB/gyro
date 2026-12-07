#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TAURI_DIR="${ROOT_DIR}/apps/tauri"
BUNDLE_DIR="${ROOT_DIR}/target/release/bundle"
OUT_DIR="${ROOT_DIR}/output/desktop"

export NO_STRIP="${NO_STRIP:-true}"
export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"

if [[ -z "${GSTREAMER_PLUGINS_DIR:-}" && ! -d "/usr/lib/gstreamer-1.0" && -d "/usr/lib64/gstreamer-1.0" ]]; then
  export GSTREAMER_PLUGINS_DIR="/usr/lib64/gstreamer-1.0"
fi
if [[ -z "${GSTREAMER_HELPERS_DIR:-}" && -d "/usr/libexec/gstreamer-1.0" ]]; then
  export GSTREAMER_HELPERS_DIR="/usr/libexec/gstreamer-1.0"
fi

rm -rf "${BUNDLE_DIR}"

TAURI_EXTRA_ARGS=()
if [[ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]]; then
  TAURI_EXTRA_ARGS+=(--config '{"bundle":{"createUpdaterArtifacts":false}}')
fi

(cd "${TAURI_DIR}" && cargo tauri build "${TAURI_EXTRA_ARGS[@]}" "$@")

mkdir -p "${OUT_DIR}"

VERSION="$(node -e "console.log(require('${TAURI_DIR}/src-tauri/tauri.conf.json').version)")"
find "${OUT_DIR}" -maxdepth 1 -type f \
  \( -name "*.AppImage" -o -name "*.rpm" -o -name "*.deb" -o -name "*.msi" -o -name "*.exe" -o -name "*.dmg" \) \
  ! -name "*${VERSION}*" -delete

find "${BUNDLE_DIR}" -maxdepth 3 -type f \
  \( -name "*.AppImage" -o -name "*.rpm" -o -name "*.deb" -o -name "*.msi" -o -name "*.exe" -o -name "*.dmg" \) \
  -exec cp -f {} "${OUT_DIR}/" \;

if command -v rpmsign >/dev/null 2>&1; then
  SIGN_KEY="${RPM_GPG_KEY:-}"
  if [[ -z "${SIGN_KEY}" && -f "${HOME}/.rpmmacros" ]] && grep -q '^%_gpg_name' "${HOME}/.rpmmacros"; then
    SIGN_KEY="__rpmmacros__"
  fi
  if [[ -n "${SIGN_KEY}" ]]; then
    for rpm_file in "${OUT_DIR}"/*"${VERSION}"*.rpm; do
      [[ -f "${rpm_file}" ]] || continue
      if [[ "${SIGN_KEY}" == "__rpmmacros__" ]]; then
        rpmsign --addsign "${rpm_file}"
      else
        rpmsign --define "_gpg_name ${SIGN_KEY}" --addsign "${rpm_file}"
      fi
    done
  fi
fi

echo ""
echo "Instaladores listos en: ${OUT_DIR}"
ls -lh "${OUT_DIR}"
