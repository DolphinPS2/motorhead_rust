#!/usr/bin/env python3
import json, os, socket, subprocess, sys, threading, urllib.request
from pathlib import Path
from PySide6.QtCore import Qt, QTimer, Signal, QObject
from PySide6.QtGui import QAction, QColor, QIcon, QPainter, QPen, QPixmap
from PySide6.QtWidgets import QApplication, QMenu, QMessageBox, QSystemTrayIcon

APP_DIR = Path(__file__).resolve().parent
REPO = "DolphinPS2/motorhead_rust"
LOCK_PORT = 47831

def make_icon() -> QIcon:
    pm = QPixmap(64, 64)
    pm.fill(Qt.transparent)
    p = QPainter(pm)
    p.setRenderHint(QPainter.Antialiasing)
    p.setBrush(QColor("#0D1117"))
    p.setPen(QPen(QColor("#00E5FF"), 4))
    p.drawRoundedRect(4, 4, 56, 56, 12, 12)
    p.setPen(QPen(QColor("#00E5FF"), 3))
    p.drawLine(16, 14, 13, 52)
    p.setPen(Qt.NoPen)
    for c in range(5):
        for r in range(4):
            wy = int(__import__("math").sin(c * 0.9) * 2)
            x = 19 + c * 7 - r
            y = 15 + r * 6 + wy
            p.setBrush(QColor("#00E5FF") if (c + r) % 2 == 0 else QColor("#212936"))
            p.drawRect(x, y, 7, 6)
    p.end()
    return QIcon(pm)

class Bridge(QObject):
    msg = Signal(str, str)

def main():
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        sock.bind(("127.0.0.1", LOCK_PORT))
        sock.listen(1)
    except OSError:
        subprocess.Popen([str(APP_DIR / "motorhead-launcher")], cwd=str(APP_DIR))
        return

    app = QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    bridge = Bridge()
    bridge.msg.connect(lambda title, text: QMessageBox.information(None, title, text))

    tray = QSystemTrayIcon(make_icon(), app)
    tray.setToolTip("Motorhead (1998) RU")
    menu = QMenu()

    def run_launcher():
        subprocess.Popen([str(APP_DIR / "motorhead-launcher")], cwd=str(APP_DIR))

    def run_game():
        subprocess.Popen([str(APP_DIR / "motorhead")], cwd=str(APP_DIR))

    def check_updates():
        def worker():
            try:
                url = f"https://github.com{REPO}/releases/latest"
                req = urllib.request.Request(url, headers={"User-Agent": "motorhead-rust-tray"})
                with urllib.request.urlopen(req, timeout=8) as resp:
                    data = json.loads(resp.read().decode("utf-8"))
                tag = data.get("tag_name", "")
                assets = data.get("assets", [])
                dl = next((a["browser_download_url"] for a in assets if a["name"].endswith(".tar.gz") and "gui" not in a["name"]), None)
                if not dl:
                    bridge.msg.emit("Motorhead", f"Актуальная версия: {tag or "v0.11.0"}")
                    return
                dest = Path.home() / "Загрузки" / f"motorhead-{tag}.tar.gz"
                dest.parent.mkdir(parents=True, exist_ok=True)
                urllib.request.urlretrieve(dl, dest)
                bridge.msg.emit("Motorhead", f"Версия {tag} загружена в: {dest}")
            except Exception as e:
                bridge.msg.emit("Motorhead", f"Ошибка проверки обновлений: {e}")
        threading.Thread(target=worker, daemon=True).start()

    a_launch = QAction("Открыть лаунчер", menu)
    a_launch.triggered.connect(run_launcher)
    a_play = QAction("Играть сразу", menu)
    a_play.triggered.connect(run_game)
    a_upd = QAction("Проверить обновления", menu)
    a_upd.triggered.connect(check_updates)
    a_exit = QAction("Выход", menu)
    a_exit.triggered.connect(app.quit)

    menu.addAction(a_launch)
    menu.addAction(a_play)
    menu.addSeparator()
    menu.addAction(a_upd)
    menu.addSeparator()
    menu.addAction(a_exit)

    tray.setContextMenu(menu)
    tray.activated.connect(lambda reason: run_launcher() if reason == QSystemTrayIcon.Trigger else None)
    tray.show()

    QTimer.singleShot(100, run_launcher)
    sys.exit(app.exec())

if __name__ == "__main__":
    main()
