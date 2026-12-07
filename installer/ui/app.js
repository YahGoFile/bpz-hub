// Wain Hub Setup. Talks to the Rust side through window.__TAURI__;
// in a normal browser it runs as a preview with made-up answers.
(() => {
  const T = window.__TAURI__;
  const $ = (id) => document.getElementById(id);
  const show = (id) => document.querySelectorAll(".screen").forEach((s) => s.classList.toggle("active", s.id === id));
  const invoke = (cmd, args) => (T ? T.core.invoke(cmd, args) : preview(cmd, args));
  const win = T ? T.window.getCurrentWindow() : null;
  let exePath = "";

  // In the real setup: no right-click menu, dev tools keys or reload.
  if (T) {
    window.addEventListener("contextmenu", (e) => e.preventDefault());
    window.addEventListener(
      "keydown",
      (e) => {
        const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
        const mod = e.ctrlKey || e.metaKey;
        if (k === "F5" || k === "F12" || (mod && e.shiftKey && "ijc".includes(k)) || (mod && "rup".includes(k))) {
          e.preventDefault();
          e.stopPropagation();
        }
      },
      true,
    );
  }

  // Preview answers (browser only).
  async function preview(cmd, args) {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms));
    if (cmd === "setup_info") return { version: "0.1.0", demo: true, payloadMb: 0, installed: null, old: ["BPZ Hub"], running: [] };
    if (cmd === "setup_install") {
      for (const id of ["close", "old", "app", "shortcuts", "finish"]) {
        args.onStep({ id, status: "run", detail: "" });
        await wait(650);
        args.onStep({ id, status: id === "close" ? "skip" : "done", detail: id === "old" ? "Removed BPZ Hub (your settings stay)" : "" });
      }
      return "";
    }
    return null;
  }

  $("min").onclick = () => win && win.minimize();
  $("close").onclick = $("finish").onclick = $("fail-close").onclick = () => (win ? win.close() : window.close());

  invoke("setup_info").then((info) => {
    $("ver").textContent = `v${info.version}`;
    if (info.installed) {
      $("welcome-title").textContent = "Update Wain Hub";
      $("welcome-lead").textContent = "Your settings, servers and history stay as they are.";
      $("install").textContent = "Update";
    }
    if (info.old && info.old.length) {
      $("opt-old-row").hidden = false;
      $("opt-old-text").textContent = `${info.old.join(" and ")} ${info.old.length > 1 ? "are" : "is"} installed. Your settings carry over.`;
    }
    if (info.running && info.running.length) {
      const n = $("running-note");
      n.hidden = false;
      n.textContent = "Wain Hub is open. Setup will close it first, then you can open it again at the end.";
    }
    if (info.demo) $("demo-note").hidden = false;
  });

  const ORDER = ["close", "old", "app", "shortcuts", "finish"];
  function onStep(step) {
    const li = document.querySelector(`[data-step="${step.id}"]`);
    if (!li) return;
    li.className = step.status;
    li.querySelector("small").textContent = step.detail || "";
    const finished = ORDER.filter((id) => /done|skip/.test(document.querySelector(`[data-step="${id}"]`).className)).length;
    const running = step.status === "run" ? 0.5 : 0;
    $("bar").style.width = `${Math.max(4, ((finished + running) / ORDER.length) * 100)}%`;
  }

  async function install() {
    document.querySelectorAll("[data-step]").forEach((li) => {
      li.className = "";
      li.querySelector("small").textContent = "";
    });
    $("bar").style.width = "4%";
    show("installing");
    const options = { desktopShortcut: $("opt-desktop").checked, startWithWindows: $("opt-start").checked, removeOld: $("opt-old").checked };
    let channel;
    if (T) {
      channel = new T.core.Channel();
      channel.onmessage = onStep;
    } else {
      channel = onStep;
    }
    try {
      exePath = await invoke("setup_install", { options, onStep: channel });
      $("bar").style.width = "100%";
      setTimeout(() => show("done"), 400);
    } catch (e) {
      $("error-text").textContent = String(e);
      show("failed");
    }
  }

  $("install").onclick = install;
  $("retry").onclick = install;
  $("launch").onclick = async () => {
    try {
      await invoke("setup_launch", { exe: exePath });
    } finally {
      if (win) win.close();
    }
  };
})();
