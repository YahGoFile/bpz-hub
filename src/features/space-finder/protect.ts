// UI hint only: hides the delete button for places the Rust safety check
// will refuse anyway (crates/storage/src/safety.rs is the real guard).

const PROTECTED_PREFIXES = [
  "c:\\windows",
  "c:\\program files",
  "c:\\program files (x86)",
  "c:\\programdata",
  "c:\\recovery",
  "c:\\boot",
];
const NEVER_NAMES = ["game-storage", "system volume information", "$recycle.bin", "windowsapps", "winsxs", "system32", "syswow64"];
const SYSTEM_FILES = ["pagefile.sys", "hiberfil.sys", "swapfile.sys", "dumpstack.log.tmp", "bootmgr"];
const MAIN_FOLDERS = ["desktop", "documents", "downloads", "pictures", "videos", "music", "appdata", "onedrive"];

export function isProtectedPath(path: string): boolean {
  const key = path.toLowerCase().replace(/\//g, "\\").replace(/\\+$/, "");
  const parts = key.split("\\").filter(Boolean);
  if (parts.length <= 1) {
    return true; // a whole drive
  }
  if (PROTECTED_PREFIXES.some((p) => key === p || key.startsWith(`${p}\\`))) {
    return true;
  }
  if (parts.some((part) => NEVER_NAMES.includes(part))) {
    return true;
  }
  if (parts.length === 2 && SYSTEM_FILES.includes(parts[1] ?? "")) {
    return true;
  }
  // C:\Users, C:\Users\<name> and the main folders inside it.
  if (parts[1] === "users" && (parts.length <= 3 || (parts.length === 4 && MAIN_FOLDERS.includes(parts[3] ?? "")))) {
    return true;
  }
  if (parts[1] === "users" && parts.length === 5 && parts[3] === "appdata" && ["local", "roaming", "locallow"].includes(parts[4] ?? "")) {
    return true;
  }
  return false;
}
