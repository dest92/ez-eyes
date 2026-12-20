set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

python := if os() == "windows" { "python" } else { "python3" }

alias file-size := size-check

default:
    @just --list

init: check deterministic size-check architecture spec-names

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

check:
    cargo check --locked --workspace --all-targets --all-features

lint:
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

deterministic:
    cargo test --locked --workspace --all-features
    cargo test --locked -p ezeyes-core

test: deterministic

test-hw:
    cargo test --locked --workspace --all-features -- --ignored --test-threads=1

perf:
    cargo build --locked --release -p ezeyes
    cargo test --locked -p ezeyes --test q0024_idle_memory_budget -- --ignored --nocapture

size-check:
    {{python}} scripts/check.py file-size

architecture:
    {{python}} scripts/check.py architecture

just-recipes:
    {{python}} scripts/check.py just-recipes

line-endings:
    {{python}} scripts/check.py line-endings

spec-names:
    {{python}} scripts/check.py spec-names

# Eval q0041: catch target-only build breaks (Linux/macOS) from any host.
cross:
    cargo clippy --locked --workspace --all-targets --all-features --target x86_64-unknown-linux-gnu -- -D warnings
    cargo clippy --locked --workspace --all-targets --all-features --target aarch64-apple-darwin -- -D warnings

toolchain:
    {{python}} scripts/check.py toolchain

deny:
    cargo deny --locked check

check-all: fmt-check check lint deterministic size-check architecture just-recipes line-endings spec-names toolchain deny
