// FiveM actions used from several places (FiveM page, Home, Ctrl K).
import { toast } from "../../components/toasts";
import { errorText } from "../../components/kit";
import { formatBytes } from "../../lib/format";
import { api as spaceApi } from "../space-finder/api";
import { hub } from "../hub/api";

export const FIVEM_CACHE_RULES = ["fivem-cache"];

/** Clears server downloads into the restore bin, with Undo. Keeps GTA files. */
export async function cleanFivemCache(): Promise<number> {
  try {
    const outcome = await spaceApi.clean(FIVEM_CACHE_RULES, false);
    const bytes = outcome.report.cleanedBytes;
    const batches = outcome.report.batches.map((b) => b.id);
    toast({
      tone: "good",
      title: bytes > 0 ? `Cleared ${formatBytes(bytes)} of FiveM cache` : "FiveM cache was already clean",
      body: outcome.report.inUseItems > 0 ? "Some files were in use; close FiveM and clean again for the rest." : "GTA game files weren't touched. Undo for 24 hours.",
      ...(batches.length > 0 ? { action: { label: "Undo", run: () => void spaceApi.restoreBatches(batches).then(() => toast({ tone: "good", title: "Cache put back" })) } } : {}),
    });
    return bytes;
  } catch (e) {
    toast({ tone: "bad", title: "Couldn't clear the cache", body: errorText(e) });
    return 0;
  }
}

export async function joinServer() {
  try {
    await hub.fivemJoin();
    toast({ tone: "good", title: "Joining your server", body: "FiveM is opening." });
  } catch (e) {
    toast({ tone: "bad", title: "Couldn't join", body: errorText(e) });
  }
}

/** Press play on any saved server: it becomes the main one and FiveM joins it. */
export async function playServer(id: string, name: string) {
  try {
    await hub.fivemPlay(id);
    toast({ tone: "good", title: `Joining ${name}`, body: "FiveM is opening. You'll load straight in." });
    return true;
  } catch (e) {
    toast({ tone: "bad", title: "Couldn't join", body: errorText(e) });
    return false;
  }
}
