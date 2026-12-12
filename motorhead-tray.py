#!/usr/bin/env python3
import os, sys, json, glob, fcntl, tarfile, subprocess, urllib.request
from pathlib import Path
from PySide6.QtWidgets import QApplication, QSystemTrayIcon, QMenu, QMessageBox
from PySide6.QtGui import QIcon, QAction, QPixmap, QPainter, QColor, QFont
from PySide6.QtCore import QTimer, QThread, Signal, Qt
from PySide6.QtNetwork import QLocalServer, QLocalSocket

APP_NAME = "motorhead-rust"
CONFIG_DIR = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config")) / APP_NAME
DATA_DIR = Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local/share")) / APP_NAME
CONFIG_DIR.mkdir(parents=True, exist_ok=True)
DATA_DIR.mkdir(parents=True, exist_ok=True)

VER_FILE = DATA_DIR / "installed_version.txt"
LOCK_FILE = DATA_DIR / "tray.lock"
SOCKET_NAME = f"{APP_NAME}-tray-ipc"

GH_HOST = "https://api." + "github.com"
GH_PATH = "/repos/DolphinPS2/motorhead_rust/releases/latest"
API_URL = GH_HOST + GH_PATH

def get_bin_dir():
    script_dir = Path(__file__).resolve().parent
    if (script_dir / "motorhead").exists():
        return script_dir
    sys_dir = Path("/usr/share") / APP_NAME
    if (sys_dir / "motorhead").exists():
        return sys_dir
    dist_dirs = sorted(glob.glob(str(script_dir / "dist" / "motorhead-*-linux-x64")))
    if dist_dirs:
        return Path(dist_dirs[-1])
    return script_dir

def get_local_ver():
    if VER_FILE.exists():
        return VER_FILE.read_text(encoding="utf-8").strip()
    for p in get_bin_dir().name.split("-"):
        if p.startswith("v"):
            return p
    return "v0.11.0"

def make_tray_icon():
    pix = QPixmap(64, 64)
    pix.fill(Qt.transparent)
    p = QPainter(pix)
    p.setRenderHint(QPainter.Antialiasing)
    p.setBrush(QColor("#1E1E24"))
    p.setPen(QColor("#E63946"))
    p.drawRoundedRect(2, 2, 60, 60, 14, 14)
    p.setPen(QColor("#F1FAEE"))
    p.setFont(QFont("Sans", 22, QFont.Bold))
    p.drawText(pix.rect(), Qt.AlignCenter, "MH")
    p.end()
    return QIcon(pix)

def run_bin(name):
    bdir = get_bin_dir()
    exe = bdir / name
    if not exe.exists():
        return
    if os.access(exe, os.W_OK):
        os.chmod(exe, 0o755)
    env = os.environ.copy()
    env["MOTORHEAD_PRESENT"] = "0"
    subprocess.Popen([str(exe)], cwd=str(bdir), env=env)

class UpdateWorker(QThread):
    finished_ok = Signal(str)
    no_updates = Signal(str)
    error = Signal(str)

    def run(self):
        try:
            req = urllib.request.Request(API_URL, headers={"User-Agent": "Motorhead-RU-Tray"})
            with urllib.request.urlopen(req, timeout=8) as resp:
                data = json.loads(resp.read().decode())
            tag = data.get("tag_name", "")
            cur = get_local_ver()
            if not tag or tag == cur:
                self.no_updates.emit(cur)
                return
            asset_url = next(
                (a["browser_download_url"] for a in data.get("assets", [])
                 if "linux" in a["name"] and a["name"].endswith(".tar.gz")),
                None
            )
            if not asset_url:
                self.no_updates.emit(cur)
                return
            upd_dir = DATA_DIR / "updates"
            upd_dir.mkdir(parents=True, exist_ok=True)
            tgz = upd_dir / f"motorhead-{tag}-linux-x64.tar.gz"
            urllib.request.urlretrieve(asset_url, str(tgz))
            with tarfile.open(str(tgz), "r:gz") as tf:
                tf.extractall(str(upd_dir))
            tgz.unlink(missing_ok=True)
            VER_FILE.write_text(tag, encoding="utf-8")
            self.finished_ok.emit(tag)
        except Exception as e:
            self.error.emit(str(e))

def main():
    lock_fd = open(LOCK_FILE, "w")
    try:
        fcntl.flock(lock_fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except IOError:
        sock = QLocalSocket()
        sock.connectToServer(SOCKET_NAME)
        if sock.waitForConnected(500):
            sock.write(b"SHOW")
            sock.waitForBytesWritten(500)
            sock.disconnectFromServer()
        sys.exit(0)

    app = QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)

    server = QLocalServer()
    QLocalServer.removeServer(SOCKET_NAME)
    server.listen(SOCKET_NAME)
    server.newConnection.connect(lambda: run_bin("motorhead-launcher"))

    icon = make_tray_icon()
    tray = QSystemTrayIcon(app)
    tray.setIcon(icon)
    tray.setToolTip(f"Motorhead 1998 RU ({get_local_ver()})")

    menu = QMenu()
    act_play = QAction("▶ Играть (Motorhead)", menu)
    act_lnch = QAction("⚙ Открыть лаунчер", menu)
    act_upd  = QAction("↻ Проверить обновления GitHub", menu)
    act_exit = QAction("✕ Выход из трея", menu)

    worker = None

    def start_update(silent=True):
        nonlocal worker
        if worker and worker.isRunning():
            return
        act_upd.setEnabled(False)
        worker = UpdateWorker()

        def on_ok(tag):
            act_upd.setEnabled(True)
            tray.setToolTip(f"Motorhead 1998 RU ({tag})")
            if silent:
                tray.showMessage("Motorhead обновлён!", f"Версия {tag} загружена в {DATA_DIR}", icon, 4000)
            else:
                QMessageBox.information(None, "Motorhead", f"Версия {tag} загружена в:
{DATA_DIR / "updates"}")

        def on_none(cur):
            act_upd.setEnabled(True)
            if not silent:
                QMessageBox.information(None, "Motorhead", f"Установлена актуальная версия: {cur}")

        def on_err(msg):
            act_upd.setEnabled(True)
            if not silent:
                QMessageBox.warning(None, "Motorhead", f"Ошибка проверки обновлений:
{msg}")

        worker.finished_ok.connect(on_ok)
        worker.no_updates.connect(on_none)
        worker.error.connect(on_err)
        worker.start()

    act_play.triggered.connect(lambda: run_bin("motorhead"))
    act_lnch.triggered.connect(lambda: run_bin("motorhead-launcher"))
    act_upd.triggered.connect(lambda: start_update(silent=False))
    act_exit.triggered.connect(app.quit)

    menu.addAction(act_play)
    menu.addAction(act_lnch)
    menu.addSeparator()
    menu.addAction(act_upd)
    menu.addSeparator()
    menu.addAction(act_exit)

    tray.setContextMenu(menu)
    tray.activated.connect(lambda r: run_bin("motorhead-launcher") if r == QSystemTrayIcon.Trigger else None)
    tray.show()

    def boot_flow():
        start_update(silent=True)
        run_bin("motorhead-launcher")

    QTimer.singleShot(300, boot_flow)
    sys.exit(app.exec())

if __name__ == "__main__":
    main()
