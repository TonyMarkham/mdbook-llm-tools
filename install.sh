#!/bin/sh
# Installs this repository's Claude Code skills and agents into a git repository, from
# this repository's files on GitHub. Nothing is installed outside that
# repository.
#
#   curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
#   sh install.sh [--ref <git ref>] [--repo <path>]
#
# Installs into <repo>/.claude/skills/:
#   mdbook-base/            the skill
#   mdbook-runbooks/        the skill, plus bin/runbook for this platform
#   mdbook-os-shells/       the skill
#   mdbook-steps/           the skill
#   mdbook-expected/        the skill
#   mdbook-source/          the skill
#   mdbook-manual-tests/    the skill, plus bin/manual-tests for this platform
#   mdbook-manual-tests-clear-history/   the skill
#
# and into <repo>/.claude/agents/:
#   mdbook-manual-tests-checker.md
#
# Each bin/ directory gets its own .gitignore, so the binaries are never
# committed. Skill and agent files are overwritten with the versions at <ref>.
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
AGENTS_DIR=".claude/agents"
# Each binary, as <name>:<the skill whose bin/ directory it goes in>.
BINARIES="runbook:mdbook-runbooks manual-tests:mdbook-manual-tests"
REF="${MDBOOK_LLM_TOOLS_REF:-main}"
TARGET_REPO="${MDBOOK_LLM_TOOLS_REPO:-.}"

# Every file of every skill, relative to skills/ in this repository. Raw GitHub
# URLs cannot list a directory, so a file missing here is not installed. Keep
# this list the same as $SkillFiles in install.ps1.
SKILL_FILES="
mdbook-base/SKILL.md
mdbook-base/assets/book.toml
mdbook-base/assets/layout.css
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
mdbook-manual-tests/SKILL.md
mdbook-manual-tests/reference/conventions.md
mdbook-manual-tests-clear-history/SKILL.md
"

# Every agent, relative to agents/ in this repository. Keep this list the same
# as $AgentFiles in install.ps1.
AGENT_FILES="
mdbook-manual-tests-checker.md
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

Installs the mdbook-base, mdbook-runbooks, mdbook-os-shells, mdbook-steps,
mdbook-expected, mdbook-source, mdbook-manual-tests and
mdbook-manual-tests-clear-history skills into <repo>/${SKILLS_DIR}/, and the
mdbook-manual-tests-checker agent into <repo>/${AGENTS_DIR}/.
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

for file in $AGENT_FILES; do
  url="${BASE_URL}/agents/${file}"
  mkdir -p "${TMP_DIR}/agents" ||
    fail "could not create a temporary directory for ${file}."
  printf '  downloading %s\n' "$url"
  download "$url" "${TMP_DIR}/agents/${file}" ||
    fail "could not download ${url}; check that '${REF}' exists and has agents/${file}."
done

mkdir -p "${TMP_DIR}/bin" ||
  fail "could not create a temporary directory for the binaries."
for entry in $BINARIES; do
  binary="${entry%%:*}"
  url="${BASE_URL}/dist/${binary}-${TARGET}"
  printf '  downloading %s\n' "$url"
  download "$url" "${TMP_DIR}/bin/${binary}" ||
    fail "could not download ${url}; check that '${REF}' exists and has dist/${binary}-${TARGET}."

  chmod 0755 "${TMP_DIR}/bin/${binary}" ||
    fail "could not make the downloaded ${binary} binary executable."

  "${TMP_DIR}/bin/${binary}" --help >/dev/null 2>&1 ||
    fail "the downloaded ${binary} binary does not run on this machine; it may be incomplete or built for another platform."
done

# Install the skill files.
for file in $SKILL_FILES; do
  destination="${REPO_ROOT}/${SKILLS_DIR}/${file}"
  mkdir -p "$(dirname "$destination")" ||
    fail "could not create $(dirname "$destination")."
  cp "${TMP_DIR}/skills/${file}" "$destination" ||
    fail "could not write ${destination}."
done

# Install the agents.
for file in $AGENT_FILES; do
  destination="${REPO_ROOT}/${AGENTS_DIR}/${file}"
  mkdir -p "$(dirname "$destination")" ||
    fail "could not create $(dirname "$destination")."
  cp "${TMP_DIR}/agents/${file}" "$destination" ||
    fail "could not write ${destination}."
done

# Install the binaries, kept out of the repository's history.
for entry in $BINARIES; do
  binary="${entry%%:*}"
  skill="${entry#*:}"
  bin_dir="${REPO_ROOT}/${SKILLS_DIR}/${skill}/bin"
  mkdir -p "$bin_dir" ||
    fail "could not create ${bin_dir}."

  if [ ! -f "${bin_dir}/.gitignore" ]; then
    printf '*\n' >"${bin_dir}/.gitignore" ||
      fail "could not write ${bin_dir}/.gitignore."
  fi

  # Copy next to the destination first, so the final rename is atomic and a
  # failed install never leaves a half-written binary in place.
  cp "${TMP_DIR}/bin/${binary}" "${bin_dir}/.${binary}.tmp" ||
    fail "could not write to ${bin_dir}."
  mv -f "${bin_dir}/.${binary}.tmp" "${bin_dir}/${binary}" ||
    fail "could not move the binary into place at ${bin_dir}/${binary}."
done

printf '%sPASS: installed mdbook-base, mdbook-runbooks, mdbook-os-shells, mdbook-steps, mdbook-expected, mdbook-source, mdbook-manual-tests and mdbook-manual-tests-clear-history to %s, and mdbook-manual-tests-checker to %s%s\n' \
  "${C_GREEN:-}" "${REPO_ROOT}/${SKILLS_DIR}" "${REPO_ROOT}/${AGENTS_DIR}" "${C_RESET:-}"
