install-local:
	cargo install --path . --force --root ~/.local

fmt:
	cargo fmt

test:
	cargo test
