wasm_target := 'wasm32-unknown-unknown'
web_dir := 'target/web'

check: fmt-check workflows typos native doc web bundle

fmt-check:
    cargo fmt --all -- --check

workflows:
    actionlint

typos:
    typos

native: cargo-check clippy test

cargo-check:
    cargo check --locked --all-targets

clippy:
    cargo clippy --locked --all-targets -- -D warnings

test:
    cargo test --locked

doc:
    RUSTDOCFLAGS="${RUSTDOCFLAGS:+$RUSTDOCFLAGS }-D warnings" cargo doc --locked --no-deps

web:
    cargo check --locked --target {{ wasm_target }} --all-targets
    cargo clippy --locked --target {{ wasm_target }} --all-targets -- -D warnings

build-web:
    wasm-pack build --target web --release --no-pack --no-typescript --no-opt \
        --no-gitignore --out-dir {{ web_dir }}/pkg -- --locked --target {{ wasm_target }}
    cp dist/index.html {{ web_dir }}/index.html

bundle: build-web
    node --input-type=module --check < {{ web_dir }}/pkg/solecraft.js
    node -e 'new WebAssembly.Module(require("node:fs").readFileSync(process.argv[1]))' \
        {{ web_dir }}/pkg/solecraft_bg.wasm

serve-web: build-web
    python3 -m http.server 8000 --bind 127.0.0.1 --directory {{ web_dir }}