.PHONY: test test-models test-ui lint format preview demo verify-vendor
test: verify-vendor
	cargo test --locked --workspace
	cargo test --locked --manifest-path crates/tinyasr/Cargo.toml

verify-vendor:
	cd vendor && shasum -a 256 -c SHA256SUMS

test-models:
	test -n "$${LOI_MODELS}"
	cargo test --release --locked --manifest-path crates/tinyasr/Cargo.toml --tests -- --ignored

test-ui:
	cargo test --locked --manifest-path apps/desktop/Cargo.toml

lint:
	cargo fmt --all --check
	cargo fmt --manifest-path crates/tinyasr/Cargo.toml --check
	cargo fmt --manifest-path apps/desktop/Cargo.toml --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo clippy --locked --manifest-path crates/tinyasr/Cargo.toml --all-targets -- -D warnings

format:
	cargo fmt --all
	cargo fmt --manifest-path crates/tinyasr/Cargo.toml
	cargo fmt --manifest-path apps/desktop/Cargo.toml

preview:
	cargo run --locked --manifest-path apps/desktop/Cargo.toml

demo:
	cargo run --quiet --locked -p loi -- demo srt

.PHONY: bridge test-bridge captions
SWIFT = xcrun swiftc -parse-as-library -swift-version 5 -target $(shell uname -m)-apple-macosx26.0
DESKTOP_TARGET = $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),apps/desktop/target)
BRIDGE_DIR = $(DESKTOP_TARGET)/debug
bridge:
	@mkdir -p "$(BRIDGE_DIR)"
	$(SWIFT) -O native/macos/Audio.swift native/macos/Bridge.swift -Xlinker -sectcreate -Xlinker __TEXT -Xlinker __info_plist -Xlinker "$(CURDIR)/native/macos/Info.plist" -o "$(BRIDGE_DIR)/loi-bridge"

test-bridge: bridge
	xcrun clang -fobjc-arc -framework AppKit native/macos/Panel.m native/macos/PanelTests.m -o "$(BRIDGE_DIR)/loi-panel-tests"
	"$(BRIDGE_DIR)/loi-panel-tests"
	$(SWIFT) native/macos/Audio.swift native/macos/BridgeTests.swift -o "$(BRIDGE_DIR)/loi-bridge-tests"
	"$(BRIDGE_DIR)/loi-bridge-tests"

ifeq ($(shell uname -s),Darwin)
preview captions: bridge
endif

captions:
	cargo run --locked --manifest-path apps/desktop/Cargo.toml -- --captions

.PHONY: test-package test-gpui check-mac app
test-package:
	python3 -B -m unittest discover -s scripts -v

test-gpui:
	cargo test --locked --manifest-path apps/desktop/Cargo.toml --features screenshots -- --test-threads=1

check-mac:
	@test "$$(uname -sm)" = "Darwin arm64" || { echo 'Requires macOS 26+ on Apple Silicon'; exit 1; }
	@xcrun --sdk macosx --show-sdk-version | awk -F. 'NR==1 && $$1>=26 {ok=1} END {exit !ok}'
	xcrun --sdk macosx metal --version

app: check-mac verify-vendor bridge
	MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --release --locked --manifest-path apps/desktop/Cargo.toml
	python3 -B scripts/package_macos.py "$(DESKTOP_TARGET)/release/loi-desktop" "$(BRIDGE_DIR)/loi-bridge"
