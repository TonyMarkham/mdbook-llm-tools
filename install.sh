#!/bin/sh
# Installs this repository's Claude Code skills into a git repository, from
# this repository's files on GitHub. Nothing is installed outside that
# repository.
#
#   curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
#   sh install.sh [--ref <git ref>] [--repo <path>]
#
# Installs into <repo>/.claude/skills/:
#   mdbook-runbooks/    the skill, plus bin/runbook for this platform
#   mdbook-os-shells/   the skill
#   mdbook-steps/       the skill
#   mdbook-expected/    the skill
#   mdbook-source/      the skill
#
# The bin/ directory gets its own .gitignore, so the binary is never
# committed. Skill files are overwritten with the versions at <ref>.
#
# Options (or environment variables):
#   --ref <git ref>   branch, tag or commit of mdbook-llm-tools to install from
#                     (MDBOOK_LLM_TOOLS_REF, default: main)
#   --repo <path>     the git repository to install into (MDBOOK_LLM_TOOLS_REPO,
#                     default: the repository containing the current directory)
#
# MDBOOK_LLM_TOOLS_BASE_URL replaces
# https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/<ref>, for a
# mirror or for testing against a local copy.

set -eu

REPO="TonyMarkham/mdbook-llm-tools"
SKILLS_DIR=".claude/skills"
BINARY="runbook"
BINARY_SKILL="mdbook-runbooks"
REF="${MDBOOK_LLM_TOOLS_REF:-main}"
TARGET_REPO="${MDBOOK_LLM_TOOLS_REPO:-.}"

# Every file of every skill, relative to skills/ in this repository. Raw GitHub
# URLs cannot list a directory, so a file missing here is not installed. Keep
# this list the same as $SkillFiles in install.ps1.
SKILL_FILES="
mdbook-runbooks/SKILL.md
mdbook-runbooks/reference/authoring.md
mdbook-runbooks/assets/book.toml
mdbook-runbooks/assets/runbook-contexts.json
mdbook-runbooks/assets/runbook.css
mdbook-runbooks/assets/runbook.js
mdbook-os-shells/SKILL.md
mdbook-os-shells/assets/os-shells.css
mdbook-os-shells/assets/os-shells.js
mdbook-os-shells/assets/highlight.js
mdbook-os-shells/assets/icons/linux.svg
mdbook-os-shells/assets/icons/macos.svg
mdbook-os-shells/assets/icons/windows.svg
mdbook-steps/SKILL.md
mdbook-steps/assets/steps.css
mdbook-steps/assets/steps.js
mdbook-expected/SKILL.md
mdbook-expected/assets/expected.css
mdbook-expected/assets/expected.js
mdbook-source/SKILL.md
mdbook-source/assets/source.css
mdbook-source/assets/source.js
"

fail() {
  printf '%sFAIL: install mdbook-llm-tools: %s%s\n' "${C_RED:-}" "$1" "${C_RESET:-}" >&2
  exit 1
}

usage() {
  cat <<EOF
usage: install.sh [--ref <git ref>] [--repo <path>]

  --ref <git ref>   branch, tag or commit of mdbook-llm-tools to install from (default: main)
  --repo <path>     git repository to install into (default: the current one)

Installs the mdbook-runbooks, mdbook-os-shells, mdbook-steps, mdbook-expected and mdbook-source skills into <repo>/${SKILLS_DIR}/.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --ref)
      [ "$#" -ge 2 ] || fail "--ref needs a branch, tag or commit."
      REF="$2"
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

BASE_URL="${MDBOOK_LLM_TOOLS_BASE_URL:-https://raw.githubusercontent.com/${REPO}/${REF}}"

command -v git >/dev/null 2>&1 ||
  fail "needs git to find the repository to install into."

REPO_ROOT="$(git -C "$TARGET_REPO" rev-parse --show-toplevel 2>/dev/null)" ||
  fail "'${TARGET_REPO}' is not inside a git repository; run this from your repository or pass --repo <path>."

OS="$(uname -s)"
ARCH="$(uname -m)"
case "${OS}/${ARCH}" in
  Linux/x86_64 | Linux/amd64) TARGET="x86_64-unknown-linux-gnu" ;;
  Linux/aarch64 | Linux/arm64) TARGET="aarch64-unknown-linux-gnu" ;;
  Darwin/x86_64) TARGET="x86_64-apple-darwin" ;;
  Darwin/arm64 | Darwin/aarch64) TARGET="aarch64-apple-darwin" ;;
  *) fail "no binary for ${OS}/${ARCH}; install.sh supports Linux and macOS on x86_64 and arm64." ;;
esac

download() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --retry 3 -o "$2" "$1"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -O "$2" "$1"
  else
    fail "needs curl or wget to download the files; install one and rerun."
  fi
}

TMP_DIR="$(mktemp -d)" || fail "could not create a temporary directory."
trap 'rm -rf "$TMP_DIR"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Download everything first, so a failed download leaves the repository as it was.
for file in $SKILL_FILES; do
  url="${BASE_URL}/skills/${file}"
  mkdir -p "${TMP_DIR}/skills/$(dirname "$file")" ||
    fail "could not create a temporary directory for ${file}."
  printf '  downloading %s\n' "$url"
  download "$url" "${TMP_DIR}/skills/${file}" ||
    fail "could not download ${url}; check that '${REF}' exists and has skills/${file}."
done

BINARY_URL="${BASE_URL}/dist/${BINARY}-${TARGET}"
printf '  downloading %s\n' "$BINARY_URL"
download "$BINARY_URL" "${TMP_DIR}/${BINARY}" ||
  fail "could not download ${BINARY_URL}; check that '${REF}' exists and has dist/${BINARY}-${TARGET}."

chmod 0755 "${TMP_DIR}/${BINARY}" ||
  fail "could not make the downloaded binary executable."

"${TMP_DIR}/${BINARY}" --help >/dev/null 2>&1 ||
  fail "the downloaded binary does not run on this machine; it may be incomplete or built for another platform."

# Install the skill files.
for file in $SKILL_FILES; do
  destination="${REPO_ROOT}/${SKILLS_DIR}/${file}"
  mkdir -p "$(dirname "$destination")" ||
    fail "could not create $(dirname "$destination")."
  cp "${TMP_DIR}/skills/${file}" "$destination" ||
    fail "could not write ${destination}."
done

# Install the binary, kept out of the repository's history.
BIN_DIR="${REPO_ROOT}/${SKILLS_DIR}/${BINARY_SKILL}/bin"
mkdir -p "$BIN_DIR" ||
  fail "could not create ${BIN_DIR}."

if [ ! -f "${BIN_DIR}/.gitignore" ]; then
  printf '*\n' >"${BIN_DIR}/.gitignore" ||
    fail "could not write ${BIN_DIR}/.gitignore."
fi

# Copy next to the destination first, so the final rename is atomic and a
# failed install never leaves a half-written binary in place.
cp "${TMP_DIR}/${BINARY}" "${BIN_DIR}/.${BINARY}.tmp" ||
  fail "could not write to ${BIN_DIR}."
mv -f "${BIN_DIR}/.${BINARY}.tmp" "${BIN_DIR}/${BINARY}" ||
  fail "could not move the binary into place at ${BIN_DIR}/${BINARY}."

printf '%sPASS: installed mdbook-runbooks, mdbook-os-shells, mdbook-steps, mdbook-expected and mdbook-source to %s%s\n' \
  "${C_GREEN:-}" "${REPO_ROOT}/${SKILLS_DIR}" "${C_RESET:-}"
