"""End-to-end test of the REAL BPZ Hub app (real Rust engine, real files).

Runs the built app under tauri-driver/WebKitWebDriver and clicks through the
app shell and Space Finder, checking results on disk, not just on screen.
Set up a fake PC first with make_fixture.py and point BPZ_E2E, LOCALAPPDATA,
TEMP and USERPROFILE at it.
"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sys
import time
from selenium import webdriver
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.common.options import ArgOptions
from selenium.webdriver.support.ui import WebDriverWait

APP = sys.argv[1]
E2E = os.environ.get("BPZ_E2E", "/tmp/e2e")
SHOTS = os.environ.get("BPZ_E2E_SHOTS", "/tmp/e2e-shots")
os.makedirs(SHOTS, exist_ok=True)
failures = []
step_no = 0


def check(ok, message):
    print(("  PASS " if ok else "  FAIL ") + message, flush=True)
    if not ok:
        failures.append(message)


def shot(name):
    global step_no
    step_no += 1
    driver.save_screenshot(f"{SHOTS}/{step_no:02d}-{name}.png")


def body_text():
    # innerText, not .text: WebKitWebDriver drops text that is mid fade-in.
    return driver.execute_script("return document.body.innerText")


def wait_text(text, timeout=30):
    WebDriverWait(driver, timeout, 0.25).until(lambda d: text.lower() in body_text().lower())


def click_button(label, exact=False, timeout=15):
    def find(d):
        for b in d.find_elements(By.CSS_SELECTOR, "button, [role=tab], [role=radio]"):
            t = b.text.strip()
            if (t == label if exact else label in t) and b.is_enabled() and b.is_displayed():
                return b
        return False
    button = WebDriverWait(driver, timeout, 0.25).until(find)
    driver.execute_script("arguments[0].scrollIntoView({block:'center'})", button)
    button.click()


def ctrl(key):
    ActionChains(driver).key_down(Keys.CONTROL).send_keys(key).key_up(Keys.CONTROL).perform()
    time.sleep(0.4)


def nav(label):
    """Click a section in the sidebar."""
    driver.find_element(By.CSS_SELECTOR, f"aside button[title^='{label} (Ctrl']").click()
    time.sleep(0.4)


def dismiss_toasts():
    for b in driver.find_elements(By.CSS_SELECTOR, "button[aria-label=Dismiss]"):
        try:
            b.click()
        except Exception:  # noqa: BLE001
            pass
    time.sleep(0.3)


def no_error_toasts(where):
    text = body_text()
    bad = [p for p in ["didn't work", "didn't run", "Couldn't", "Something went wrong"] if p in text]
    check(not bad, f"no error messages on screen ({where}) {bad if bad else ''}")


options = ArgOptions()
options.set_capability("browserName", "wry")
options.set_capability("tauri:options", {"application": APP})
driver = webdriver.Remote("http://127.0.0.1:4444", options=options)
driver.set_window_size(1600, 1000)

try:
    print("0. App shell: Home, live status bar, sidebar, shortcuts")
    wait_text("Get race-ready", 40)
    footer = driver.find_element(By.TAG_NAME, "footer")
    WebDriverWait(driver, 10, 0.25).until(lambda d: "%" in footer.text)
    check("CPU" in footer.text and "RAM" in footer.text and "free" in footer.text, f"status bar shows real numbers: {footer.text.replace(chr(10), ' ')}")
    check("Preview with sample data" not in body_text(), "running on the real backend")
    shot("home")
    ctrl("3")
    wait_text("Add your server", 15)
    check("cfx.re/join" in body_text().lower(), "Ctrl 3 opens FiveM, asking for the server link")

    print("0b. Any FiveM server: real names, switching between saved servers")
    import fake_fivem
    fake_fivem.start(30121, "Sunset City RP", ["Kez", "Jonno", "Maz"], 128, pure=2)
    fake_fivem.start(30122, "Harbour Heights", ["Robbo"], 64)
    box = driver.find_element(By.CSS_SELECTOR, "input[aria-label='Server link, code or IP']")
    box.send_keys("connect 127.0.0.1:30121")
    wait_text("Found: Sunset City RP", 20)
    check("3/128 players" in body_text(), "lookup shows the live player count before adding")
    click_button("Add server")
    wait_text("JOIN", 20)
    text = body_text()
    check("Sunset City RP" in text and "Metro" not in text, "the card shows the server's own name")
    check("128" in text, "max players come from the server")
    check("blocks client mods" in text, "pure mode 2 warning comes from the server's settings")
    click_button("Add another server")
    box = driver.find_element(By.CSS_SELECTOR, "input[aria-label='Server link, code or IP']")
    box.send_keys("127.0.0.1:30122")
    wait_text("Found: Harbour Heights", 20)
    click_button("Add server")
    wait_text("JOIN", 20)
    time.sleep(1)
    check("Harbour Heights" in body_text(), "adding a second server shows its name")
    radios = driver.find_elements(By.CSS_SELECTOR, "[role=radiogroup][aria-label='Saved servers'] [role=radio]")
    check(len(radios) == 2, "both servers are saved as switches")
    [r for r in radios if r.text.strip() == "Sunset City RP"][0].click()
    WebDriverWait(driver, 20, 0.5).until(lambda d: "blocks client mods" in body_text())
    check("Sunset City RP" in body_text(), "switching back shows the first server again")
    box_bad = None
    click_button("Add another server")
    box = driver.find_element(By.CSS_SELECTOR, "input[aria-label='Server link, code or IP']")
    box.send_keys("not a server!")
    wait_text("doesn't look like a server", 15)
    check(True, "nonsense input gets a plain explanation")
    click_button("Cancel")
    shot("fivem-servers")
    # Every section opens on the real backend without crashing (Windows-only parts show a clear message here on Linux).
    for key, title in [("2", "Games"), ("4", "PC Stats"), ("5", "Network"), ("6", "Audio"), ("8", "Apps")]:
        ctrl(key)
        time.sleep(2.5)
        text = body_text()
        check(title in text and "Something went wrong" not in text, f"Ctrl {key} opens {title}")
        shot(title.lower().replace(" ", "-"))
    ctrl("4")
    WebDriverWait(driver, 15, 0.5).until(lambda d: "Processor" in body_text() or "PROCESSOR" in body_text())
    check("%" in body_text(), "PC Stats shows live CPU numbers from the real backend")
    ctrl("5")
    time.sleep(1)
    ctrl("k")
    palette = driver.find_elements(By.CSS_SELECTOR, "[role=dialog][aria-label='Command palette']")
    check(len(palette) == 1, "Ctrl K opens search")
    if palette:
        driver.switch_to.active_element.send_keys("redline")
        time.sleep(0.3)
        driver.switch_to.active_element.send_keys(Keys.ENTER)
        time.sleep(0.3)
        check(driver.execute_script("return document.documentElement.dataset.theme") == "redline", "search switched the theme to Redline")
        shot("redline")
    nav("Settings")
    click_button("Ice")
    check(driver.execute_script("return document.documentElement.dataset.theme") == "ice", "Settings switched back to Ice")
    nav("Optimize")

    print("1. Optimize opens Space Finder and lists drives")
    wait_text("Space Finder", 40)
    WebDriverWait(driver, 30).until(lambda d: len(d.find_elements(By.CSS_SELECTOR, "[role=radio]")) > 0)
    drives = [r.text.replace("\n", " ") for r in driver.find_elements(By.CSS_SELECTOR, "[role=radio]")]
    check(len(drives) > 0, f"drives listed: {drives[:4]}")
    shot("start")

    print("2. Quick wins finds the FiveM cache and old temp files (real rules, real files)")
    click_button("Quick wins")
    wait_text("FiveM server downloads", 60)
    text = body_text()
    check("Your temp files" in text, "old temp files found")
    check("Old installers in Downloads" in text, "old installer in Downloads found")
    shot("quick-wins")

    print("3. Clean with preview, then Undo")
    # Tick the 'your call' installers rule too.
    for row in driver.find_elements(By.CSS_SELECTOR, "input[type=checkbox]"):
        if row.get_attribute("aria-label") == "Clean Old installers in Downloads" and not row.is_selected():
            driver.execute_script("arguments[0].scrollIntoView({block:'center'})", row)
            time.sleep(0.2)
            row.click()
    click_button("Preview clean-up")
    wait_text("Here's exactly what goes")
    shot("clean-preview")
    click_button("Clean ", timeout=10)
    wait_text("Freed", 30)
    shot("cleaned")
    cache = f"{E2E}/local/FiveM/FiveM.app/data/server-cache/metro_cars.rpf"
    check(not os.path.exists(cache), "FiveM server cache moved off disk")
    check(os.path.exists(f"{E2E}/local/FiveM/FiveM.app/data/game-storage/gta.rpf"), "FiveM game-storage untouched")
    check(not os.path.exists(f"{E2E}/temp/old_setup.tmp"), "old temp file cleaned")
    check(os.path.exists(f"{E2E}/temp/fresh.tmp"), "new temp file (under 2 days) kept")
    check(not os.path.exists(f"{E2E}/home/Downloads/OldInstaller.exe"), "old installer cleaned")
    check(os.path.exists(f"{E2E}/home/Downloads/clip.mp4"), "non-installer in Downloads kept")
    no_error_toasts("after clean")

    print("3b. Undo history lists the clean-up and undoes it")
    click_button("Undo history", exact=True)
    wait_text("can still be undone", 20)
    wait_text("Quick wins:", 10)
    check("Quick wins:" in body_text(), "clean-up is in the history")
    shot("history")
    history = driver.find_element(By.CSS_SELECTOR, "ul[aria-label='Undo history']")
    history.find_element(By.XPATH, ".//button[normalize-space()='Undo']").click()
    wait_text("Put back", 30)
    wait_text("Undone or expired", 20)
    time.sleep(0.5)
    check(os.path.exists(cache), "Undo put the FiveM cache back")
    check(os.path.exists(f"{E2E}/temp/old_setup.tmp"), "Undo put the temp file back")
    check(os.path.exists(f"{E2E}/home/Downloads/OldInstaller.exe"), "Undo put the installer back")
    shot("undone")
    click_button("Space Finder", exact=True)

    print("4. Recycle Bin tab (no Windows bin here, so the empty state)")
    click_button("Recycle Bin")
    wait_text("Your Recycle Bin is empty", 30)
    shot("recycle")

    print("5. Duplicates finds the copied clip and removes one copy")
    click_button("Duplicates")
    click_button("Find duplicates")
    wait_text("Space taken by extra copies", 60)
    text = body_text()
    check("clip" in text, "duplicate clip found")
    shot("dupes")
    dismiss_toasts()
    click_button("Remove 1 copy")
    click_button("Move ", timeout=10)
    wait_text("Removed 1 copy", 30)
    copies = [p for p in [f"{E2E}/home/Downloads/clip.mp4", f"{E2E}/home/Desktop/clip (1).mp4"] if os.path.exists(p)]
    check(len(copies) == 1, f"exactly one copy left on disk: {copies}")
    no_error_toasts("after duplicates")
    shot("dupes-removed")

    print("6. Scan a drive for real and use the map")
    click_button("Map")
    radios = driver.find_elements(By.CSS_SELECTOR, "[role=radio]")
    # Pick the smallest drive so the scan is quick.
    target_drive = next((r for r in radios if 'claude-code' in r.text), radios[-1])
    target_drive.click()
    click_button("Scan ")
    shot("scanning")
    WebDriverWait(driver, 240, 0.5).until(lambda d: "Scan again" in body_text() or "Couldn't scan" in body_text())
    check("Couldn't scan" not in body_text(), "scan finished without an error")
    WebDriverWait(driver, 10, 0.25).until(lambda d: len(d.find_elements(By.CSS_SELECTOR, "[aria-label^='Map of'] button")) > 0)
    blocks = driver.find_elements(By.CSS_SELECTOR, "[aria-label^='Map of'] button")
    check(len(blocks) > 0, f"map shows {len(blocks)} blocks")
    shot("map")
    if blocks:
        target = next((b for b in blocks if b.size["width"] > 80 and b.size["height"] > 50), blocks[0])
        driver.execute_script("arguments[0].dispatchEvent(new MouseEvent('dblclick', {bubbles:true}))", target)
        time.sleep(1)
        crumbs = driver.find_elements(By.CSS_SELECTOR, "nav[aria-label='Folder path'] button")
        check(len(crumbs) >= 2 or "folder" not in target.get_attribute("title").lower(), f"double-click went into a folder (breadcrumb depth {len(crumbs)})")
        shot("map-inside")
    click_button("Biggest files")
    time.sleep(0.5)
    rows = driver.find_elements(By.CSS_SELECTOR, "tbody tr")
    check(len(rows) > 0, f"biggest files listed ({len(rows)} rows)")
    shot("biggest")
    click_button("File types")
    time.sleep(0.5)
    check("take up the most space" in body_text(), "file types summary shown")
    shot("types")
    click_button("What grew")
    time.sleep(0.5)
    grew = body_text().lower()
    check("first scan" in grew or " since " in grew, "what grew shows the first-scan note or the changes since last time")
    no_error_toasts("end")
except Exception as error:  # noqa: BLE001
    failures.append(f"crashed: {type(error).__name__}: {error}")
    print("  FAIL crashed:", error)
    shot("crash")
finally:
    driver.quit()

print("\nRESULT:", "ALL PASSED" if not failures else f"{len(failures)} FAILED")
for f in failures:
    print(" -", f)
sys.exit(1 if failures else 0)

