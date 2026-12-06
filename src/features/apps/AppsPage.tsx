import { useEffect, useMemo, useState } from "react";
import { ArrowUpCircle, Check, Download, FileUp, Package as PackageIcon, Search, Store, Trash2, X } from "lucide-react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { Button, Card, Chip, Dialog, Skeleton, StateMessage, Tabs } from "../../components/ui";
import { LoadError, PageHead, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { isTauri } from "../../lib/tauri";
import { hub } from "../hub/api";
import type { CatalogApp, Package } from "../hub/types";
import { useQueue, verb, type Action } from "./queue";

type Tab = "discover" | "installed" | "updates";

/** Coloured letter tile (no remote icons: nothing is fetched from the web). */
function AppIcon({ name }: { name: string }) {
  const hue = [...name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 3);
  return (
    <span className="grid size-10 shrink-0 place-items-center rounded-lg font-display text-lg font-bold text-white" style={{ background: `linear-gradient(145deg, hsl(${hue} 60% 45%), hsl(${(hue + 40) % 360} 65% 28%))` }}>
      {name.replace(/[^A-Za-z0-9]/g, "").slice(0, 1).toUpperCase() || "?"}
    </span>
  );
}

function QueuePanel() {
  const { jobs, clearDone } = useQueue();
  if (jobs.length === 0) return null;
  const busy = jobs.some((j) => j.status === "running" || j.status === "queued");
  return (
    <Card className="gap-2">
      <div className="flex items-center gap-2">
        <Download size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">{busy ? "Installing" : "Finished"}</h3>
        {!busy && (
          <Button size="s" look="ghost" icon={<X size={13} />} onClick={clearDone}>
            Clear
          </Button>
        )}
      </div>
      <ul className="flex flex-col">
        {jobs.map((j) => (
          <li key={j.key} className="flex items-center gap-3 border-t border-line py-2 first:border-t-0">
            <AppIcon name={j.name} />
            <span className="min-w-0 flex-1">
              <b className="block truncate text-[13px] font-medium">
                {verb(j.action, j.status === "done")} {j.name}
              </b>
              {j.status === "running" && (
                <span className="mt-1 block h-1.5 overflow-hidden rounded-full bg-hover">
                  <span className="block h-full rounded-full bg-acc transition-[width] duration-300" style={{ width: `${Math.max(4, j.percent)}%` }} />
                </span>
              )}
              <small className={`block truncate text-xs ${j.status === "error" ? "text-bad" : "text-mute"}`}>
                {j.status === "queued" ? "Waiting its turn" : j.status === "running" ? j.line || "Downloading…" : j.message}
              </small>
            </span>
            {j.status === "done" && <Check size={16} className="text-good" />}
          </li>
        ))}
      </ul>
      {busy && <small className="text-xs text-faint">Some installers ask Windows for permission; say yes in the popup.</small>}
    </Card>
  );
}

function AppRow({ app, installed, update, onAction }: { app: { id: string; name: string; blurb?: string; version?: string }; installed?: Package; update?: boolean; onAction: (a: Action) => void }) {
  const queued = useQueue((s) => s.jobs.some((j) => j.id === app.id && (j.status === "queued" || j.status === "running")));
  return (
    <li className="flex items-center gap-3 rounded-lg border border-line bg-card p-3">
      <AppIcon name={app.name} />
      <span className="min-w-0 flex-1">
        <b className="block truncate text-[14px] font-medium">{app.name}</b>
        <small className="block truncate text-xs text-mute">{app.blurb ?? app.id}</small>
      </span>
      {installed && !update && <Chip tone="good">Installed</Chip>}
      {queued ? (
        <Button size="s" disabled>
          In queue
        </Button>
      ) : update ? (
        <Button size="s" look="primary" icon={<ArrowUpCircle size={14} />} onClick={() => onAction("upgrade")}>
          Update
        </Button>
      ) : installed ? null : (
        <Button size="s" look="primary" icon={<Download size={14} />} onClick={() => onAction("install")}>
          Install
        </Button>
      )}
    </li>
  );
}

export function AppsPage() {
  const catalog = useLoad(() => hub.catalog());
  const version = useQueue((s) => s.version);
  const installed = useLoad(() => hub.installedApps(version > 0), [version]);
  const updates = useLoad(() => hub.appUpdates(), [version]);
  const add = useQueue((s) => s.add);
  const [tab, setTab] = useState<Tab>("discover");
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Package[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [category, setCategory] = useState("All");
  const [removing, setRemoving] = useState<Package | null>(null);
  const [filter, setFilter] = useState("");

  // Search winget as you type (after a short pause).
  useEffect(() => {
    const q = query.trim();
    if (q.length < 2) {
      setResults(null);
      return;
    }
    setSearching(true);
    const timer = window.setTimeout(() => {
      hub
        .searchApps(q)
        .then(setResults)
        .catch((e) => toast({ tone: "bad", title: "Search didn't work", body: errorText(e) }))
        .finally(() => setSearching(false));
    }, 500);
    return () => window.clearTimeout(timer);
  }, [query]);

  const isInstalled = (id: string) => installed.data?.find((p) => p.id.toLowerCase() === id.toLowerCase());
  const hasUpdate = (id: string) => updates.data?.some((p) => p.id.toLowerCase() === id.toLowerCase()) ?? false;
  const queue = (a: { id: string; name: string }, action: Action) => add([{ id: a.id, name: a.name, action }]);

  const categories = useMemo(() => ["All", ...new Set((catalog.data?.apps ?? []).map((a) => a.category))], [catalog.data]);
  const shown: CatalogApp[] = (catalog.data?.apps ?? []).filter((a) => category === "All" || a.category === category);

  const installFile = async () => {
    if (!isTauri()) {
      toast({ tone: "info", title: "Installing from a file works in the app" });
      return;
    }
    const file = await openDialog({ multiple: false, filters: [{ name: "Installer", extensions: ["exe", "msi", "msix", "appx"] }], title: "Pick an installer" });
    if (typeof file === "string") {
      await hub.installFile(file).catch((e) => toast({ tone: "bad", title: "Couldn't start it", body: errorText(e) }));
    }
  };

  const updateAll = () => add((updates.data ?? []).map((p) => ({ id: p.id, name: p.name, action: "upgrade" as const })));
  const noWinget = catalog.data && !catalog.data.winget;

  return (
    <div className="flex flex-col gap-5 animate-in">
      <PageHead
        title="Apps"
        blurb="Install any app in one click, straight from the official source, with no ads or bundled extras. Keep everything up to date."
        chip={catalog.data?.winget && <Chip tone="neutral" dot={false}>winget {catalog.data.winget}</Chip>}
        actions={
          <>
            <Button icon={<FileUp size={16} />} onClick={() => void installFile()}>
              Install from a file
            </Button>
            <Button look="primary" icon={<ArrowUpCircle size={16} />} disabled={!updates.data?.length} onClick={updateAll}>
              {updates.data?.length ? `Update all (${updates.data.length})` : "All up to date"}
            </Button>
          </>
        }
      />

      {noWinget && (
        <StateMessage
          kind="error"
          icon={<Store size={24} />}
          title="winget isn't on this PC yet"
          body={'It comes with Windows as "App Installer". Get it free from the Microsoft Store, then come back.'}
          actions={<Button look="primary" onClick={() => void hub.audioOpen("app-installer").catch(() => undefined)}>Open Microsoft Store</Button>}
        />
      )}

      <label className="flex h-11 items-center gap-3 rounded-lg border border-line bg-card px-4 text-faint focus-within:border-acc">
        <Search size={18} />
        <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search any app: Minecraft, Audacity, WinRAR…" aria-label="Search apps" className="flex-1 bg-transparent text-[14px] text-ink outline-none" style={{ outline: "none" }} />
        {searching && <span className="text-xs">Searching…</span>}
        {query && (
          <button type="button" aria-label="Clear search" onClick={() => setQuery("")} className="hover:text-ink">
            <X size={16} />
          </button>
        )}
      </label>

      <QueuePanel />

      {results !== null ? (
        <section className="flex flex-col gap-2">
          <h2 className="label-caps">{results.length} results for “{query.trim()}”</h2>
          {results.length === 0 && !searching && <p className="text-[13px] text-mute">Nothing found. Try a shorter name.</p>}
          <ul className="grid grid-cols-1 gap-2 xl:grid-cols-2">
            {results.map((p) => (
              <AppRow key={p.id} app={{ id: p.id, name: p.name, blurb: `${p.id} · ${p.version}` }} installed={isInstalled(p.id)} update={hasUpdate(p.id)} onAction={(a) => queue(p, a)} />
            ))}
          </ul>
        </section>
      ) : (
        <>
          <div>
            <Tabs
              items={[
                { id: "discover", label: "Discover" },
                { id: "installed", label: `Installed${installed.data ? ` (${installed.data.length})` : ""}` },
                { id: "updates", label: `Updates${updates.data?.length ? ` (${updates.data.length})` : ""}` },
              ]}
              value={tab}
              onChange={setTab}
            />
          </div>

          {tab === "discover" && (
            <>
              {catalog.state === "loading" && <Skeleton className="h-40 rounded-lg" />}
              {catalog.state === "error" && !catalog.data && <LoadError error={catalog.error} onRetry={() => void catalog.reload()} />}
              {catalog.data && (
                <>
                  <section className="flex flex-col gap-3">
                    <h2 className="label-caps">Bundles: one click, everything in order</h2>
                    <div className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-4">
                      {catalog.data.bundles.map((b) => {
                        const missing = b.apps.filter((id) => !isInstalled(id));
                        return (
                          <Card key={b.id} className="gap-2">
                            <div className="flex items-center gap-2">
                              <PackageIcon size={16} className="text-acc" />
                              <h3 className="flex-1 font-semibold">{b.name}</h3>
                            </div>
                            <p className="text-xs text-mute">{b.blurb}</p>
                            <small className="text-xs text-faint">{missing.length === 0 ? "All installed" : `${missing.length} of ${b.apps.length} to install`}</small>
                            <Button
                              look="primary"
                              size="s"
                              className="mt-auto self-start"
                              disabled={missing.length === 0}
                              onClick={() => add(missing.map((id) => ({ id, name: catalog.data!.apps.find((a) => a.id === id)?.name ?? id, action: "install" as const })))}
                            >
                              {missing.length === 0 ? "Done" : `Install ${missing.length}`}
                            </Button>
                          </Card>
                        );
                      })}
                    </div>
                  </section>
                  <section className="flex flex-col gap-3">
                    <div className="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Category">
                      {categories.map((c) => (
                        <button key={c} type="button" role="radio" aria-checked={category === c} onClick={() => setCategory(c)} className={`h-8 rounded-full px-3 text-[13px] ${category === c ? "bg-acc text-on" : "bg-raised text-mute hover:text-ink"}`}>
                          {c}
                        </button>
                      ))}
                    </div>
                    <ul className="grid grid-cols-1 gap-2 xl:grid-cols-2">
                      {shown.map((a) => (
                        <AppRow key={a.id} app={a} installed={isInstalled(a.id)} update={hasUpdate(a.id)} onAction={(act) => queue(a, act)} />
                      ))}
                    </ul>
                    <small className="text-xs text-faint">
                      Apps come from Microsoft's winget catalogue, which downloads each app from its maker. The NVIDIA App isn't in it:{" "}
                      <button type="button" className="text-acc underline-offset-2 hover:underline" onClick={() => void hub.audioOpen("nvidia-app")}>
                        get it from nvidia.com
                      </button>
                      .
                    </small>
                  </section>
                </>
              )}
            </>
          )}

          {tab === "installed" && (
            <section className="flex flex-col gap-3">
              <input value={filter} onChange={(e) => setFilter(e.target.value)} placeholder="Filter installed apps" aria-label="Filter installed apps" className="h-9 w-[320px] rounded-md border border-line bg-card px-3 text-[13px]" />
              {installed.state === "loading" && <Skeleton className="h-60 rounded-lg" />}
              {installed.state === "error" && !installed.data && <LoadError error={installed.error} onRetry={() => void installed.reload()} />}
              <Card className="gap-0 p-0">
                <ul>
                  {installed.data
                    ?.filter((p) => !filter || p.name.toLowerCase().includes(filter.toLowerCase()))
                    .map((p) => (
                      <li key={p.id} className="flex items-center gap-3 border-t border-line px-5 py-2.5 first:border-t-0">
                        <span className="min-w-0 flex-1">
                          <b className="block truncate text-[13px] font-medium">{p.name}</b>
                          <small className="font-mono text-[11px] text-faint">
                            {p.version}
                            {p.available ? ` → ${p.available}` : ""}
                          </small>
                        </span>
                        {p.available && (
                          <Button size="s" look="primary" icon={<ArrowUpCircle size={13} />} onClick={() => queue(p, "upgrade")}>
                            Update
                          </Button>
                        )}
                        {p.source === "winget" || p.id.includes(".") ? (
                          <Button size="s" look="ghost" icon={<Trash2 size={13} />} onClick={() => setRemoving(p)}>
                            Uninstall
                          </Button>
                        ) : null}
                      </li>
                    ))}
                </ul>
              </Card>
            </section>
          )}

          {tab === "updates" && (
            <section className="flex flex-col gap-3">
              {updates.state === "loading" && <Skeleton className="h-40 rounded-lg" />}
              {updates.state === "error" && !updates.data && <LoadError error={updates.error} onRetry={() => void updates.reload()} />}
              {updates.data?.length === 0 && <StateMessage kind="empty" icon={<Check size={24} />} title="Everything's up to date" body="Wain Hub checks again each time you open Apps." />}
              <ul className="grid grid-cols-1 gap-2 xl:grid-cols-2">
                {updates.data?.map((p) => (
                  <AppRow key={p.id} app={{ id: p.id, name: p.name, blurb: `${p.version} → ${p.available}` }} update onAction={(a) => queue(p, a)} />
                ))}
              </ul>
            </section>
          )}
        </>
      )}

      <Dialog
        open={removing !== null}
        title={`Uninstall ${removing?.name ?? ""}?`}
        description="Its own uninstaller runs quietly. Your files in Documents aren't touched."
        icon={<Trash2 size={18} />}
        onClose={() => setRemoving(null)}
        footer={
          <>
            <span className="flex-1" />
            <Button look="ghost" onClick={() => setRemoving(null)}>
              Cancel
            </Button>
            <Button
              look="danger"
              onClick={() => {
                if (removing) queue(removing, "uninstall");
                setRemoving(null);
              }}
            >
              Uninstall
            </Button>
          </>
        }
      />
    </div>
  );
}
