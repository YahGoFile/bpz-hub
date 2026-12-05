"""Builds the fake PC the end-to-end test cleans: a FiveM folder, temp files,
Downloads and a duplicated clip. Usage: python3 make_fixture.py /tmp/e2e-run1
(use a new folder each run; the test moves files around)."""
import os
import sys
import time

root = sys.argv[1]
DAY = 86_400
now = time.time()


def make(rel, size, age_days=0, content=None):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(content if content is not None else os.urandom(size))
    stamp = now - age_days * DAY
    os.utime(path, (stamp, stamp))


make("local/FiveM/FiveM.app/data/server-cache/metro_cars.rpf", 3_000_000)
make("local/FiveM/FiveM.app/data/cache/ui.bin", 1_000_000)
make("local/FiveM/FiveM.app/data/game-storage/gta.rpf", 5_000_000)  # must never be touched
make("temp/old_setup.tmp", 2_000_000, age_days=10)
make("temp/fresh.tmp", 500_000)  # under 2 days: kept
make("home/Downloads/OldInstaller.exe", 4_000_000, age_days=60)
clip = os.urandom(6_000_000)
make("home/Downloads/clip.mp4", 0, content=clip)
make("home/Desktop/clip (1).mp4", 0, content=clip)
for folder in ["home/Documents", "home/Videos"]:
    os.makedirs(os.path.join(root, folder), exist_ok=True)
print(root)
