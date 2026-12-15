import type { Login } from "../items.ts";
import { parseOrigin } from "../matching.ts";
import { parseTotp } from "../totp.ts";
import {
  CREDENTIAL_LIMITS,
  checkDeniedCommand,
  runGuarded,
  sanitizeMultiline,
  sanitizeSecret,
  sanitizeText,
  sanitizeUrls,
} from "./runner.ts";
import { ProviderError } from "./types.ts";
import type { ExecFn, ExternalLogin, ProviderDeps } from "./types.ts";

export const APPLE_CSV_HEADERS = ["Title", "URL", "Username", "Password", "Notes", "OTPAuth"] as const;

const HEADER_ALIASES: Readonly<Record<string, "title" | "url" | "username" | "password" | "notes" | "totp" | "type">> = {
  title: "title",
  name: "title",
  service: "title",
  account: "title",
  url: "url",
  urls: "url",
  website: "url",
  webaddress: "url",
  loginuri: "url",
  uri: "url",
  origin: "url",
  hostname: "url",
  username: "username",
  loginusername: "username",
  user: "username",
  email: "username",
  login: "username",
  password: "password",
  loginpassword: "password",
  pass: "password",
  notes: "notes",
  note: "notes",
  extra: "notes",
  comment: "notes",
  otpauth: "totp",
  otp: "totp",
  totp: "totp",
  logintotp: "totp",
  onetimepassword: "totp",
  otpauthurl: "totp",
  type: "type",
};

const FORMULA_TRIGGER = /^[=+\-@\t\r]/;
const BARE_HOST_PATTERN = /^[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?)+(?::\d{1,5})?(?:\/[^\s]*)?$/i;

function normalizeHeaderKey(header: string): string {
  return header.trim().toLowerCase().replace(/[^a-z0-9]/g, "");
}

export function parseCsvRows(rawText: string): string[][] {
  const text = rawText.startsWith("\uFEFF") ? rawText.slice(1) : rawText;
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let inQuotes = false;
  let index = 0;

  while (index < text.length) {
    const ch = text[index]!;
    if (inQuotes) {
      if (ch === '"') {
        if (text[index + 1] === '"') {
          field += '"';
          index += 2;
        } else {
          inQuotes = false;
          index++;
        }
      } else {
        field += ch;
        index++;
      }
      continue;
    }
    if (ch === '"' && field.length === 0) {
      inQuotes = true;
      index++;
      continue;
    }
    if (ch === ",") {
      row.push(field);
      field = "";
      index++;
      continue;
    }
    if (ch === "\r" || ch === "\n") {
      row.push(field);
      field = "";
      if (row.some((cell) => cell.length > 0)) rows.push(row);
      row = [];
      if (ch === "\r" && text[index + 1] === "\n") index += 2;
      else index++;
      continue;
    }
    field += ch;
    index++;
  }

  if (field.length > 0 || row.length > 0) {
    row.push(field);
    if (row.some((cell) => cell.length > 0)) rows.push(row);
  }
  return rows;
}

function splitUrls(raw: string): string[] {
  const pieces = raw
    .split(/[\n,;]+/)
    .map((part) => part.trim())
    .filter(Boolean);
  const normalized: string[] = [];
  for (const piece of pieces) {
    if (parseOrigin(piece)) {
      normalized.push(piece);
    } else if (BARE_HOST_PATTERN.test(piece)) {
      const prefixed = `https://${piece}`;
      if (parseOrigin(prefixed)) normalized.push(prefixed);
    }
  }
  return sanitizeUrls(normalized, CREDENTIAL_LIMITS.urlsPerItem);
}

function validTotpValue(raw: string): string | undefined {
  const trimmed = raw.trim();
  if (!trimmed) return undefined;
  try {
    parseTotp(trimmed, true);
    return trimmed;
  } catch {
    return undefined;
  }
}

function buildCsvExternalId(urls: readonly string[], username: string, title: string, fallbackIndex: number): string {
  const primaryOrigin = urls.map((url) => parseOrigin(url)?.origin).find((origin) => origin !== undefined) ?? "";
  const keyParts = [primaryOrigin, username.trim().toLowerCase(), primaryOrigin ? "" : title.trim().toLowerCase()].filter(Boolean);
  return keyParts.length ? `csv:${keyParts.join("|")}` : `csv:row-${fallbackIndex}`;
}

export function parsePasswordsCsv(text: string, now = Date.now()): { logins: ExternalLogin[]; skipped: number } {
  const rows = parseCsvRows(text);
  if (rows.length < 2) return { logins: [], skipped: 0 };
  const headers = rows[0]!;
  const columns: Partial<Record<"title" | "url" | "username" | "password" | "notes" | "totp" | "type", number>> = {};
  for (let col = 0; col < headers.length; col++) {
    const key = HEADER_ALIASES[normalizeHeaderKey(headers[col]!)];
    if (key && columns[key] === undefined) columns[key] = col;
  }
  if (columns.url === undefined && columns.username === undefined && columns.password === undefined) {
    return { logins: [], skipped: rows.length - 1 };
  }
  const logins: ExternalLogin[] = [];
  const seenIds = new Map<string, number>();
  let skipped = 0;

  for (let rowIndex = 1; rowIndex < rows.length; rowIndex++) {
    const cells = rows[rowIndex]!;
    const cell = (key: keyof typeof columns): string => {
      const col = columns[key];
      return col !== undefined && col < cells.length ? cells[col]! : "";
    };
    const itemType = cell("type").trim().toLowerCase();
    if (itemType && itemType !== "login") {
      skipped++;
      continue;
    }
    const rawTitle = sanitizeText(cell("title"), CREDENTIAL_LIMITS.title);
    const urls = splitUrls(cell("url"));
    const username = sanitizeText(cell("username"), CREDENTIAL_LIMITS.username);
    const password = sanitizeSecret(cell("password"), CREDENTIAL_LIMITS.password);
    const notes = sanitizeMultiline(cell("notes"), CREDENTIAL_LIMITS.notes);
    const totp = validTotpValue(cell("totp"));
    if (!rawTitle && urls.length === 0 && !username && !password) {
      skipped++;
      continue;
    }
    const fallbackTitle = urls[0] ? (parseOrigin(urls[0])?.host ?? "Untitled Login") : username || "Untitled Login";
    const title = rawTitle || fallbackTitle;
    const baseId = buildCsvExternalId(urls, username, title, rowIndex);
    const duplicateCount = seenIds.get(baseId) ?? 0;
    seenIds.set(baseId, duplicateCount + 1);
    const externalId = duplicateCount === 0 ? baseId : `${baseId}#${duplicateCount + 1}`;
    logins.push({
      externalId,
      title,
      username,
      password,
      urls,
      ...(notes ? { notes } : {}),
      ...(totp ? { totp } : {}),
      updatedAt: now,
    });
  }
  return { logins, skipped };
}

function escapeCsvCell(value: string, neutralizeFormula = false): string {
  const safe = neutralizeFormula && FORMULA_TRIGGER.test(value) ? `'${value}` : value;
  if (/[",\r\n]/.test(safe)) {
    return `"${safe.replace(/"/g, '""')}"`;
  }
  return safe;
}

export function formatApplePasswordsCsv(
  logins: readonly Pick<Login, "title" | "urls" | "username" | "password" | "notes" | "totp">[],
): string {
  const lines: string[] = [APPLE_CSV_HEADERS.join(",")];
  for (const login of logins) {
    const urlCell = login.urls.join(",");
    const row = [
      escapeCsvCell(login.title, true),
      escapeCsvCell(urlCell, false),
      escapeCsvCell(login.username, false),
      escapeCsvCell(login.password, false),
      escapeCsvCell(login.notes ?? "", true),
      escapeCsvCell(login.totp ?? "", false),
    ];
    lines.push(row.join(","));
  }
  return `${lines.join("\r\n")}\r\n`;
}

export async function openApplePasswordsApp(
  target: ExecFn | Pick<ProviderDeps, "exec" | "fs" | "homeDir">,
): Promise<void> {
  const args = ["-b", "com.apple.Passwords"];
  const denied = checkDeniedCommand("open", args);
  if (denied.denied) {
    throw new ProviderError("denied", `Refused ${denied.command}: ${denied.reason}`);
  }
  const result =
    typeof target === "function"
      ? await target("open", args, { timeoutMs: 15_000 })
      : await runGuarded(target, "open", args, { timeoutMs: 15_000 });
  if (result.code !== 0) {
    throw new ProviderError("failed", result.stderr.trim() || "Could not open Apple Passwords");
  }
}
