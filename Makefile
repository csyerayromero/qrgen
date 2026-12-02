BINARY = qrgen
INSTALL_DIR = /usr/local/bin

.PHONY: build install uninstall clean

build:
	cargo build --release

install: build
	sudo cp target/release/$(BINARY) $(INSTALL_DIR)/$(BINARY)
	sudo chmod 755 $(INSTALL_DIR)/$(BINARY)

uninstall:
	sudo rm -f $(INSTALL_DIR)/$(BINARY)

clean:
	cargo clean

