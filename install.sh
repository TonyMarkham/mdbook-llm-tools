#!/bin/sh
# Installs the runbook binary into a git repository, from this repository's
# GitHub releases. Nothing is installed outside that repository.
#
#   curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
#   sh install.sh [--version <tag>] [--repo <path>]
#
# The binary goes to <repo>/.claude/skills/mdbook-runbooks/bin/runbook, next
# to the skill that uses it. That bin/ directory gets its own .gitignore, so
# the binary is never committed.
#
# Options (or environment variables):
#   --version <tag>   release to install, such as v0.1.0 (RUNBOOK_VERSION, default: latest)
#   --repo <path>     the git repository to install into (RUNBOOK_REPO, default: the
#                     repository containing the current directory)
#
# RUNBOOK_BASE_URL replaces https://github.com/TonyMarkham/mdbook-llm-tools/releases,
# for a mirror or for testing against a local copy.

set -eu

REPO="TonyMarkham/mdbook-llm-tools"
BINARY="runbook"
SKILL_BIN=".claude/skills/mdbook-runbooks/bin"
VERSION="${RUNBOOK_VERSION:-latest}"
TARGET_REPO="${RUNBOOK_REPO:-.}"
BASE_URL="${RUNBOOK_BASE_URL:-https://github.com/${REPO}/releases}"

fail() {
  printf '%sFAIL: install runbook: %s%s\n' "${C_RED:-}" "$1" "${C_RESET:-}" >&2
  exit 1
}

usage() {
  cat <<EOF
usage: install.sh [--version <tag>] [--repo <path>]

  --version <tag>   release to install, such as v0.1.0 (default: latest)
  --repo <path>     git repository to install into (default: the current one)

Installs to <repo>/${SKILL_BIN}/${BINARY}.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --version)
      [ "$#" -ge 2 ] || fail "--version needs a release tag, such as v0.1.0."
      VERSION="$2"
      shift 2
      ;;
    --repo)
      [ "$#" -ge 2 ] || fail "--repo needs the path of a git repository."
      TARGET_REPO="$2"
      shift 2
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      fail "unexpected argument '$1'; run with --help for usage."
      ;;
  esac
done

command -v git >/dev/null 2>&1 ||
  fail "needs git to find the repository to install into."

REPO_ROOT="$(git -C "$TARGET_REPO" rev-parse --show-toplevel 2>/dev/null)" ||
  fail "'${TARGET_REPO}' is not inside a git repository; run this from your repository or pass --repo <path>."

OS="$(uname -s)"
ARCH="$(uname -m)"
case "${OS}/${ARCH}" in
  Linux/x86_64 | Linux/amd64) TARGET="x86_64-unknown-linux-gnu" ;;
  *) fail "no prebuilt binary for ${OS}/${ARCH} yet; only Linux x86_64 is published." ;;
esac

ASSET="${BINARY}-${TARGET}"
if [ "$VERSION" = "latest" ]; then
  URL="${BASE_URL}/latest/download/${ASSET}"
else
  URL="${BASE_URL}/download/${VERSION}/${ASSET}"
fi

download() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --retry 3 -o "$2" "$1"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -O "$2" "$1"
  else
    fail "needs curl or wget to download the binary; install one and rerun."
  fi
}

TMP_DIR="$(mktemp -d)" || fail "could not create a temporary directory."
trap 'rm -rf "$TMP_DIR"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

printf '  downloading %s\n' "$URL"
download "$URL" "${TMP_DIR}/${BINARY}" ||
  fail "could not download ${URL}; check that release '${VERSION}' is published and has ${ASSET}."

chmod 0755 "${TMP_DIR}/${BINARY}" ||
  fail "could not make the downloaded binary executable."

"${TMP_DIR}/${BINARY}" --help >/dev/null 2>&1 ||
  fail "the downloaded binary does not run on this machine; it may be incomplete or built for another platform."

INSTALL_DIR="${REPO_ROOT}/${SKILL_BIN}"
mkdir -p "$INSTALL_DIR" ||
  fail "could not create ${INSTALL_DIR}."

# Keep the binary out of the repository's history.
if [ ! -f "${INSTALL_DIR}/.gitignore" ]; then
  printf '*\n' >"${INSTALL_DIR}/.gitignore" ||
    fail "could not write ${INSTALL_DIR}/.gitignore."
fi

# Copy next to the destination first, so the final rename is atomic and a
# failed install never leaves a half-written binary in place.
cp "${TMP_DIR}/${BINARY}" "${INSTALL_DIR}/.${BINARY}.tmp" ||
  fail "could not write to ${INSTALL_DIR}."
mv -f "${INSTALL_DIR}/.${BINARY}.tmp" "${INSTALL_DIR}/${BINARY}" ||
  fail "could not move the binary into place at ${INSTALL_DIR}/${BINARY}."

printf '%sPASS: installed %s to %s%s\n' "${C_GREEN:-}" "$BINARY" "${INSTALL_DIR}/${BINARY}" "${C_RESET:-}"
