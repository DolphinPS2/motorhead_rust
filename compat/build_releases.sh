#!/usr/bin/env bash
set -e
VER="0.11.0"
PKG="motorhead-rust"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SRC="$ROOT/dist/motorhead-v${VER}-linux-x64"
OUT="$ROOT/dist/releases"
TMP="$ROOT/dist/.pkg_tmp"

rm -rf "$OUT" "$TMP"
mkdir -p "$OUT" "$TMP"

# 1. Clean portable tar.gz
STAGE_TGZ="$TMP/motorhead-v${VER}-linux-x64"
mkdir -p "$STAGE_TGZ/game_files"
cp -f "$SRC/motorhead" "$SRC/motorhead-launcher" "$SRC/motorhead-tray.py" "$ROOT/README.md" "$ROOT/LICENSE" "$STAGE_TGZ/"
cp -f "$ROOT/dist/game_files/README.txt" "$STAGE_TGZ/game_files/"
tar -czf "$OUT/motorhead-v${VER}-linux-x64.tar.gz" -C "$TMP" "motorhead-v${VER}-linux-x64"

# Common FHS tree for .deb / .pkg.tar.zst / .AppImage
FHS="$TMP/fhs"
mkdir -p "$FHS/usr/bin" "$FHS/usr/share/$PKG/game_files" "$FHS/usr/share/applications" "$FHS/usr/share/metainfo" "$FHS/usr/share/icons/hicolor/scalable/apps" "$FHS/usr/share/icons/hicolor/256x256/apps"
cp -f "$SRC/motorhead" "$SRC/motorhead-launcher" "$SRC/motorhead-tray.py" "$ROOT/README.md" "$ROOT/LICENSE" "$FHS/usr/share/$PKG/"
cp -f "$ROOT/dist/game_files/README.txt" "$FHS/usr/share/$PKG/game_files/"
cp -f "$ROOT/compat/launcher.sh" "$FHS/usr/bin/$PKG"
cp -f "$ROOT/compat/motorhead-rust.desktop" "$FHS/usr/share/applications/"
cp -f "$ROOT/snap/gui/motorhead-rust.svg" "$FHS/usr/share/icons/hicolor/scalable/apps/"
cp -f "$ROOT/compat/motorhead-rust.png" "$FHS/usr/share/icons/hicolor/256x256/apps/"
cp -f "$ROOT/compat/motorhead-rust.appdata.xml" "$FHS/usr/share/metainfo/"
chmod 755 "$FHS/usr/bin/$PKG" "$FHS/usr/share/$PKG/motorhead" "$FHS/usr/share/$PKG/motorhead-launcher" "$FHS/usr/share/$PKG/motorhead-tray.py"

# 2. Debian/Ubuntu .deb
DEB="$TMP/deb"
mkdir -p "$DEB/DEBIAN"
cp -a "$FHS/usr" "$DEB/"
cat > "$DEB/DEBIAN/control" << EOF
Package: $PKG
Version: $VER
Section: games
Priority: optional
Architecture: amd64
Depends: python3, python3-venv, python3-pip
Maintainer: DolphinPS2 <dolphinps2@https://github.com>
Description: Native Rust port of Motorhead (1998) with RU/EN Launcher
EOF
if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb --build --root-owner-group "$DEB" "$OUT/${PKG}_${VER}_amd64.deb"
else
    (cd "$DEB" && echo "2.0" > debian-binary && tar -czf control.tar.gz -C DEBIAN . && tar -czf data.tar.gz usr && ar r "$OUT/${PKG}_${VER}_amd64.deb" debian-binary control.tar.gz data.tar.gz 2>/dev/null)
fi

# 3. Arch/CachyOS .pkg.tar.zst
ARCH="$TMP/arch"
mkdir -p "$ARCH"
cp -a "$FHS/usr" "$ARCH/"
SIZE_BYTES=$(du -sb "$ARCH/usr" | awk "{print \$1}")
cat > "$ARCH/.PKGINFO" << EOF
pkgname = $PKG
pkgver = ${VER}-1
pkgdesc = Native Rust port of Motorhead (1998) with RU/EN Launcher
url = https://github.com
builddate = $(date +%s)
packager = DolphinPS2
size = $SIZE_BYTES
arch = x86_64
license = MIT
depend = python
depend = pyside6
EOF
if command -v zstd >/dev/null 2>&1; then
    tar --zstd -cf "$OUT/${PKG}-${VER}-1-x86_64.pkg.tar.zst" -C "$ARCH" .PKGINFO usr
fi

# 4. GUI Installer .tar.gz + self-extracting .run
GUI="$TMP/gui/${PKG}-${VER}-installer"
mkdir -p "$GUI/app/game_files"
cp -f "$SRC/motorhead" "$SRC/motorhead-launcher" "$SRC/motorhead-tray.py" "$ROOT/README.md" "$ROOT/LICENSE" "$GUI/app/"
cp -f "$ROOT/dist/game_files/README.txt" "$GUI/app/game_files/"
cp -f "$ROOT/compat/launcher.sh" "$ROOT/compat/install_universal.sh" "$ROOT/snap/gui/motorhead-rust.svg" "$GUI/"
cat > "$GUI/INSTALL.desktop" << EOF
[Desktop Entry]
Type=Application
Name=Установить Motorhead (1998) RU
Exec=bash -c ""\$(dirname "\$1")/install_universal.sh"" _ %k
Icon=system-software-install
Terminal=false
EOF
chmod +x "$GUI/install_universal.sh" "$GUI/INSTALL.desktop"
tar -czf "$OUT/${PKG}-${VER}-gui-installer.tar.gz" -C "$TMP/gui" "${PKG}-${VER}-installer"

cat > "$OUT/${PKG}-${VER}-linux.run" << "RUNHDR"
#!/usr/bin/env bash
set -e
TMP_RUN="$(mktemp -d)"
trap "rm -rf "$TMP_RUN"" EXIT
ARCHIVE_LINE=$(awk "/^__ARCHIVE_BELOW__/ {print NR + 1; exit 0;}" "$0")
tail -n+"$ARCHIVE_LINE" "$0" | tar -xz -C "$TMP_RUN"
bash "$TMP_RUN/"*/install_universal.sh
exit 0
__ARCHIVE_BELOW__
RUNHDR
cat "$OUT/${PKG}-${VER}-gui-installer.tar.gz" >> "$OUT/${PKG}-${VER}-linux.run"
chmod +x "$OUT/${PKG}-${VER}-linux.run"

# 5. AppImage (if appimagetool is installed)
if false && command -v appimagetool >/dev/null 2>&1; then
    APPDIR="$TMP/AppDir"
    cp -a "$FHS/usr" "$APPDIR/"
    cp -f "$ROOT/compat/motorhead-rust.desktop" "$APPDIR/"
    cp -f "$ROOT/compat/motorhead-rust.png" "$APPDIR/motorhead-rust.png"
cp -f "$ROOT/compat/motorhead-rust.png" "$APPDIR/.DirIcon"
    ln -sf "usr/bin/$PKG" "$APPDIR/AppRun"
    ARCH=x86_64 appimagetool "$APPDIR" "$OUT/${PKG}-${VER}-x86_64.AppImage"
fi


# 6. Snap package (.snap via mksquashfs)
if command -v mksquashfs >/dev/null 2>&1; then
    SNAPDIR="$TMP/snap_root"
    mkdir -p "$SNAPDIR/meta/gui"
    cp -a "$FHS/usr" "$SNAPDIR/"
    cp -f "$ROOT/snap/gui/motorhead-rust.desktop" "$SNAPDIR/meta/gui/"
    cp -f "$ROOT/snap/gui/motorhead-rust.svg" "$SNAPDIR/meta/gui/"
    cp -f "$ROOT/compat/motorhead-rust.png" "$SNAPDIR/meta/gui/"
    cat > "$SNAPDIR/meta/snap.yaml" << SNAPEOF
name: motorhead-rust
version: "$VER"
summary: Native Rust port of Motorhead (1998) with RU/EN Launcher
description: |
  Native Rust port of Motorhead (1998) with bilingual RU/EN launcher,
  12 themes, HiDPI F10 menu, and system tray integration.
grade: stable
confinement: strict
base: core24
architectures:
  - amd64
apps:
  motorhead-rust:
    command: usr/bin/motorhead-rust
    desktop: meta/gui/motorhead-rust.desktop
    plugs:
      - home
      - network
      - network-bind
      - x11
      - wayland
      - desktop
      - desktop-legacy
      - unity7
      - opengl
      - audio-playback
SNAPEOF
    mksquashfs "$SNAPDIR" "$OUT/${PKG}_${VER}_amd64.snap" -noappend -no-xattrs -comp xz -all-root >/dev/null
fi

rm -rf "$TMP"
ls -lh "$OUT"
