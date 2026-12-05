// Plain-English numbers for the UI. Sizes use 1 GB = 1,000,000,000 bytes,
// the same as Windows' drive sizes on the box (Explorer uses 1024s; we say
// so in Settings › About).

const UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

export interface SizeParts {
  value: string;
  unit: string;
}

/** Splits a size into a number and a unit, for "big number + small unit" cards. */
export function sizeParts(bytes: number): SizeParts {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return { value: "0", unit: "B" };
  }
  let index = 0;
  let value = bytes;
  while (value >= 1000 && index < UNITS.length - 1) {
    value /= 1000;
    index += 1;
  }
  const decimals = index === 0 ? 0 : value >= 100 ? 0 : 1;
  return { value: value.toFixed(decimals), unit: UNITS[index] ?? "B" };
}

export function formatBytes(bytes: number): string {
  const { value, unit } = sizeParts(bytes);
  return `${value} ${unit}`;
}

/** "+2.4 GB" / "−800 MB" for growth. Uses a real minus sign. */
export function formatDelta(bytes: number): string {
  const sign = bytes > 0 ? "+" : bytes < 0 ? "−" : "";
  return `${sign}${formatBytes(Math.abs(bytes))}`;
}

export function formatCount(count: number): string {
  return new Intl.NumberFormat("en-AU").format(Math.round(count));
}

/** "just now", "5 minutes ago", "3 days ago", "2 years ago". */
export function timeAgo(unixSeconds: number | null | undefined, nowSeconds: number): string {
  if (unixSeconds === null || unixSeconds === undefined) {
    return "unknown";
  }
  const diff = Math.max(0, nowSeconds - unixSeconds);
  const steps: Array<[number, string]> = [
    [60, "second"],
    [60, "minute"],
    [24, "hour"],
    [30, "day"],
    [12, "month"],
    [Number.POSITIVE_INFINITY, "year"],
  ];
  if (diff < 45) {
    return "just now";
  }
  let value = diff;
  for (const [size, name] of steps) {
    if (value < size) {
      const whole = Math.round(value);
      return `${whole} ${name}${whole === 1 ? "" : "s"} ago`;
    }
    value /= size;
  }
  return "a long time ago";
}

export function formatDate(unixSeconds: number | null | undefined): string {
  if (unixSeconds === null || unixSeconds === undefined) {
    return "unknown";
  }
  return new Date(unixSeconds * 1000).toLocaleDateString("en-AU", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

/** Last part of a Windows or Unix path. */
export function baseName(path: string): string {
  const parts = path.split(/[\\/]/).filter((part) => part.length > 0);
  return parts[parts.length - 1] ?? path;
}

/** Folder part of a path. */
export function folderOf(path: string): string {
  const index = Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"));
  return index > 0 ? path.slice(0, index) : path;
}

export function percent(part: number, whole: number): number {
  if (whole <= 0) {
    return 0;
  }
  return Math.min(100, Math.max(0, (part / whole) * 100));
}

/** "1 file", "3 files", "1,204 folders". Pass the plural when it isn't just +s. */
export function plural(count: number, one: string, many = `${one}s`): string {
  return `${formatCount(count)} ${count === 1 ? one : many}`;
}
