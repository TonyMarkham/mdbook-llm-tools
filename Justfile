# Builds the tooling binaries for every supported platform into dist/, which
# is committed so installers can fetch the binaries straight from the
# repository.
#
# Cross-compiling uses cargo-zigbuild, which needs zig on PATH. Run
# `just setup` once to add the Rust targets and cargo-zigbuild.

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

bin := "runbook"
package := "runbook"
dist := "dist"

# Every platform a binary is published for.
targets := "x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-apple-darwin aarch64-apple-darwin x86_64-pc-windows-gnu"

# List the recipes.
default:
    @just --list

# Add the Rust targets and install cargo-zigbuild. zig must be installed separately.
setup:
    rustup target add {{ targets }}
    cargo install --locked cargo-zigbuild

# Build every target into dist/.
dist: clean-dist (build "x86_64-unknown-linux-gnu") (build "aarch64-unknown-linux-gnu") (build "x86_64-apple-darwin") (build "aarch64-apple-darwin") (build "x86_64-pc-windows-gnu")

# Build one target and copy its binary into dist/ as runbook-<target>[.exe].
build target: _make-dist
    cargo zigbuild --release --locked --package {{ package }} --target {{ target }}
    just _copy {{ target }} {{ if target =~ 'windows' { ".exe" } else { "" } }}

[unix]
_copy target ext="":
    cp "target/{{ target }}/release/{{ bin }}{{ ext }}" "{{ dist }}/{{ bin }}-{{ target }}{{ ext }}"

[windows]
_copy target ext="":
    Copy-Item -Force "target/{{ target }}/release/{{ bin }}{{ ext }}" "{{ dist }}/{{ bin }}-{{ target }}{{ ext }}"

[unix]
_make-dist:
    mkdir -p {{ dist }}

[windows]
_make-dist:
    New-Item -ItemType Directory -Force {{ dist }} | Out-Null

# Remove everything in dist/, so a dropped target never lingers.
[unix]
clean-dist:
    rm -rf {{ dist }}

[windows]
clean-dist:
    if (Test-Path {{ dist }}) { Remove-Item -Recurse -Force {{ dist }} }
