#!/usr/bin/env python3
import os, sys, json, glob, tarfile, subprocess, urllib.request
from PySide6.QtWidgets import QApplication, QSystemTrayIcon, QMenu, QMessageBox
from PySide6.QtGui import QIcon, QAction
from PySide6.QtCore import QTimer

BASE_DIR = "/run/media/dolphin/SeaGate/motorhead_rust"
DIST_DIR = os.path.join(BASE_DIR, "dist")
VER_FILE = os.path.join(DIST_DIR, ".installed_version")
API_URL  = "https://api." + "github.com/repos/RadiatorTwo/motorhead_rust/releases/latest"

def get_bin_dir():
    dirs = sorted(glob.glob(os.path.join(DIST_DIR, "motorhead-*-linux-x64")))
    return dirs[-1] if dirs else os.path.join(DIST_DIR, "motorhead-v0.10.0-linux-x64")

def get_local_ver():
    if os.path.exists(VER_FILE):
        return open(VER_FILE).read().strip()
    b = os.path.basename(get_bin_dir())
    parts = b.split("-")
    return parts[1] if len(parts) > 1 else "v0.10.0"

def check_and_update(silent=True, parent=None):
    try:
        req = urllib.request.Request(API_URL, headers={"User-Agent": "Motorhead-AutoUpdater"})
        data = json.loads(urllib.request.urlopen(req, timeout=6).read().decode())
        tag = data.get("tag_name", "")
        cur = get_local_ver()
        if not tag or tag == cur:
            if not silent:
                QMessageBox.information(parent, "Motorhead", f"Установлена актуальная версия: {cur}")
            return False
        asset_url = next((a["browser_download_url"] for a in data.get("assets", []) if "linux" in a["name"] and a["name"].endswith(".tar.gz")), None)
        if not asset_url:
            return False
        tgz = os.path.join(DIST_DIR, f"motorhead-{tag}-linux-x64.tar.gz")
        urllib.request.urlretrieve(asset_url, tgz)
        with tarfile.open(tgz, "r:gz") as tf:
            tf.extractall(DIST_DIR)
        os.remove(tgz)
        open(VER_FILE, "w").write(tag)
        if not silent:
            QMessageBox.information(parent, "Motorhead", f"Обновлено до версии {tag}!")
        return True
    except Exception as e:
        if not silent:
            QMessageBox.warning(parent, "Motorhead", "Ошибка проверки обновлений: " + str(e))
        return False

def run_bin(name):
    bdir = get_bin_dir()
    exe = os.path.join(bdir, name)
    if os.path.exists(exe):
        os.chmod(exe, 0o755)
        env = os.environ.copy(); env["MOTORHEAD_PRESENT"] = "0"; subprocess.Popen([exe], cwd=bdir, env=env)

app = QApplication(sys.argv)
app.setQuitOnLastWindowClosed(False)

icon = QIcon.fromTheme("applications-games")
tray = QSystemTrayIcon(icon, app)
tray.setToolTip(f"Motorhead 1998 Native ({get_local_ver()})")

menu = QMenu()
act_play = QAction("▶ Играть (Motorhead)", menu)
act_lnch = QAction("⚙ Открыть лаунчер", menu)
act_upd  = QAction("↻ Проверить обновления GitHub", menu)
act_exit = QAction("✕ Выход из трея", menu)

act_play.triggered.connect(lambda: run_bin("motorhead"))
act_lnch.triggered.connect(lambda: run_bin("motorhead-launcher"))
def on_upd():
    if check_and_update(silent=False):
        tray.setToolTip(f"Motorhead 1998 Native ({get_local_ver()})")
act_upd.triggered.connect(on_upd)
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
    if check_and_update(silent=True):
        tray.setToolTip(f"Motorhead 1998 Native ({get_local_ver()})")
        tray.showMessage("Motorhead обновлён!", f"Новая версия {get_local_ver()} загружена с GitHub", icon, 4000)
    run_bin("motorhead-launcher")

QTimer.singleShot(300, boot_flow)
sys.exit(app.exec())
