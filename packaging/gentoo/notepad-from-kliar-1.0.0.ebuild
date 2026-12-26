# Copyright 2026 Kliar-creator
# Distributed under the terms of the GNU General Public License v2

EAPI=8

RUST_MIN_VER="1.92.0"

CRATES="
	autocfg@1.5.2
	bitflags@2.13.2
	cairo-rs@0.22.11
	cairo-sys-rs@0.22.9
	cfg-expr@0.20.11
	cfg-if@1.0.5
	core_detect@1.0.0
	encoding_rs@0.8.44
	equivalent@1.0.3
	field-offset@0.3.7
	futures-channel@0.3.34
	futures-core@0.3.34
	futures-executor@0.3.34
	futures-io@0.3.34
	futures-macro@0.3.34
	futures-task@0.3.34
	futures-util@0.3.34
	gdk-pixbuf@0.22.11
	gdk-pixbuf-sys@0.22.9
	gdk4@0.11.5
	gdk4-sys@0.11.5
	gio@0.22.11
	gio-sys@0.22.11
	glib@0.22.11
	glib-macros@0.22.11
	glib-sys@0.22.11
	gobject-sys@0.22.9
	graphene-rs@0.22.8
	graphene-sys@0.22.9
	gsk4@0.11.5
	gsk4-sys@0.11.5
	gtk4@0.11.5
	gtk4-macros@0.11.5
	gtk4-sys@0.11.5
	hashbrown@0.17.2
	heck@0.5.0
	indexmap@2.15.0
	libc@0.2.192
	memchr@2.8.4
	memoffset@0.9.1
	multiversion_no_op@1.0.0
	pango@0.22.9
	pango-sys@0.22.11
	pin-project-lite@0.2.19
	pkg-config@0.3.34
	proc-macro-crate@3.5.0
	proc-macro2@1.0.107
	quote@1.0.47
	rustversion@1.0.23
	scopeguard@1.2.0
	serde_core@1.0.230
	serde_derive@1.0.230
	serde_spanned@1.1.3
	simdutf8@0.1.5
	slab@0.4.12
	smallvec@1.16.7
	syn@3.0.10
	system-deps@9.0.1
	target-lexicon@0.13.5
	toml@1.2.3+spec-1.1.0
	toml_datetime@1.1.3+spec-1.1.0
	toml_edit@0.25.22+spec-1.1.0
	toml_parser@1.1.7+spec-1.1.0
	toml_writer@1.2.0+spec-1.1.0
	unicode-ident@1.0.27
	version-compare@0.2.2
	windows-link@0.2.1
	windows-sys@0.61.2
	winnow@1.0.5
"

inherit cargo xdg-utils

DESCRIPTION="Простой текстовый редактор для Linux в духе Windows Notepad (GTK 4)"
HOMEPAGE="https://github.com/Kliar-creator/NotepadFromKliar"
SRC_URI="https://github.com/Kliar-creator/NotepadFromKliar/archive/refs/tags/v${PV}.tar.gz -> ${P}.tar.gz
	$(cargo_crate_uris)"

LICENSE="MIT"
SLOT="0"
KEYWORDS="~amd64 ~arm64"

DEPEND=">=gui-libs/gtk-4.10:4"
RDEPEND="${DEPEND}
	x11-misc/xdg-utils
	x11-themes/hicolor-icon-theme"
BDEPEND="virtual/pkgconfig"

S="${WORKDIR}/NotepadFromKliar-${PV}"

src_configure() {
	cargo_src_configure --locked
}

src_install() {
	cargo_src_install

	local app_id="io.github.kliar.NotepadFromKliar"
	local bin_path="/usr/bin/${PN}"
	local size

	insinto /usr/share/licenses/${PN}
	doins LICENSE
	dodoc README.md CHANGELOG.md

	for size in 16 22 24 32 48 64 128 256 512; do
		insinto "/usr/share/icons/hicolor/${size}x${size}/apps"
		newins "assets/icons/${size}x${size}.png" "${app_id}.png"
	done

	sed "s|@BIN@|${bin_path}|g" "assets/${app_id}.desktop.in" \
		> "${T}/${app_id}.desktop" || die
	domenu "${T}/${app_id}.desktop"

	sed "s|@BIN@|${bin_path}|g" \
		"assets/open-in-notepad-from-kliar.desktop.in" \
		> "${T}/open-in-notepad-from-kliar.desktop" || die
	chmod 0755 "${T}/open-in-notepad-from-kliar.desktop" || die
	exeinto /usr/share/kio/servicemenus
	doexe "${T}/open-in-notepad-from-kliar.desktop"
}

pkg_postinst() {
	xdg_desktop_database_update
	xdg_icon_cache_update
}

pkg_postrm() {
	xdg_desktop_database_update
	xdg_icon_cache_update
}
