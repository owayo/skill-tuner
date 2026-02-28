.PHONY: build install uninstall clean

PREFIX ?= $(HOME)/.cargo/bin

build:
	cargo build --release

install: build
	cp target/release/skill-tuner $(PREFIX)/skill-tuner
	@echo "Installed skill-tuner to $(PREFIX)/skill-tuner"

uninstall:
	rm -f $(PREFIX)/skill-tuner
	@echo "Removed skill-tuner from $(PREFIX)/skill-tuner"

clean:
	cargo clean
