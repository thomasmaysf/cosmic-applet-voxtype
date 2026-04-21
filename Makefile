APP_ID := dev.voxtype.CosmicAppletVoxtype
BIN := cosmic-applet-voxtype
PREFIX ?= /usr
DESTDIR ?=

BINDIR := $(DESTDIR)$(PREFIX)/bin
DESKTOPDIR := $(DESTDIR)$(PREFIX)/share/applications

.PHONY: build release install uninstall clean

build:
	cargo build

release:
	cargo build --release

install: release
	install -d "$(BINDIR)"
	install -Dm0755 "target/release/$(BIN)" "$(BINDIR)/$(BIN)"
	install -d "$(DESKTOPDIR)"
	install -Dm0644 "data/$(APP_ID).desktop" "$(DESKTOPDIR)/$(APP_ID).desktop"

uninstall:
	rm -f "$(BINDIR)/$(BIN)"
	rm -f "$(DESKTOPDIR)/$(APP_ID).desktop"

clean:
	cargo clean
