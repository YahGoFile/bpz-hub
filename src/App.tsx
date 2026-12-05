// Temporary host: the full app shell (sidebar, title bar, status bar) is
// build step 1. Until then the window shows Space Finder on its own.
import { Toaster } from "./components/toasts";
import { SpaceFinderPage } from "./features/space-finder/SpaceFinderPage";

export function App() {
  return (
    <main className="min-h-full overflow-auto scroll-thin px-8 py-7">
      <SpaceFinderPage />
      <Toaster />
    </main>
  );
}
