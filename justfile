default:
    @just --list

[group('solve')]
run year day part input="input":
    cargo run --release -- {{year}} {{day}} {{part}} {{input}}

[group('solve')]
sample year day part:
    just run {{year}} {{day}} {{part}} sample

[group('solve')]
debug year day part input="input":
    AOC_DEBUG=1 just run {{year}} {{day}} {{part}} {{input}}

[group('solve')]
new year day:
    cargo run -q -p scaffold -- {{year}} {{day}}

[group('animations')]
animate year day part input="input":
    AOC_ANIMATE=1 CARGO_TARGET_DIR=target/animate cargo run --release --features animate -- {{year}} {{day}} {{part}} {{input}}

[group('animations')]
view name="":
    celluloid animations{{ if name == "" { "" } else { "/" + name + ".json" } }}

[group('dev')]
build:
    cargo build --release

[group('dev')]
check:
    cargo check --workspace

[group('dev')]
fmt:
    cargo fmt --all

[group('dev')]
clippy:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy --workspace --all-targets --all-features -- -D warnings

[group('dev')]
audit:
    cargo audit

[group('dev')]
ci:
    cargo fmt --all --check
    just clippy
    just audit
