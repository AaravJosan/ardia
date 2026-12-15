import assert from "node:assert/strict";
import { test } from "node:test";

import { fromBase64, fromUtf8 } from "../src/bytes.ts";
import { Controller } from "../src/controller.ts";
import type { Login } from "../src/items.ts";
import { LockedError } from "../src/vault.ts";
import {
  ALLOWED_BINARIES,
  IntegrationManager,
  PROVIDERS_STATE_KEY,
  ProviderError,
  ProviderLane,
  VETTED_DIRS,
  bitwarden,
  checkDeniedCommand,
  formatApplePasswordsCsv,
  looksWiped,
  onepassword,
  openApplePasswordsApp,
  parsePasswordsCsv,
  protonpass,
  resolveBinary,
  sanitizeText,
} from "../src/providers/index.ts";
import type { ExecFn, ExecOptions, ExecResult, FsLike } from "../src/providers/index.ts";
import { FakeServer } from "./fakeServer.ts";
import { backend, clock, fromFetch, memoryClipboard, memorySecrets, memoryStorage } from "./helpers.ts";

const MASTER_PASSWORD = "correct horse battery staple";
const VALID_TOTP_URI = "otpauth://totp/GitHub:octo?secret=JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP&issuer=GitHub";
const VALID_TOTP_2 = "otpauth://totp/Example:alice?secret=MFRGGZDFMZTWQ2LKMFRGGZDFMZTWQ2LK&issuer=Example";

type ExecCall = { binary: string; args: string[]; options?: ExecOptions };

function mockFs(initialFiles: Record<string, string> = {}) {
  const files = new Map<string, string>(Object.entries(initialFiles));
  const watchers = new Map<string, Set<() => void>>();
  const removed: string[] = [];
  const fs: FsLike = {
    async exists(path: string) {
      return files.has(path);
    },
    async readText(path: string) {
      const value = files.get(path);
      if (value === undefined) throw new Error(`ENOENT: ${path}`);
      return value;
    },
    async remove(path: string) {
      files.delete(path);
      removed.push(path);
    },
    async watch(path: string, onChange: () => void) {
      let set = watchers.get(path);
      if (!set) {
        set = new Set();
        watchers.set(path, set);
      }
      set.add(onChange);
      return () => {
        set?.delete(onChange);
      };
    },
  };
  return {
    fs,
    files,
    removed,
    watchers,
    triggerChange(path: string) {
      for (const listener of watchers.get(path) ?? []) listener();
    },
  };
}

function deferred<T>() {
  let resolve: (value: T) => void = () => {};
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

async function setupHarness(options: {
  files?: Record<string, string>;
  handler?: (call: ExecCall) => ExecResult | Promise<ExecResult>;
  openUrl?: (url: string) => void | Promise<void>;
} = {}) {
  const server = new FakeServer();
  const time = clock(Date.parse("2026-12-15T10:00:00Z"));
  const secrets = memorySecrets();
  const storage = memoryStorage();
  const controller = new Controller({
    http: fromFetch(server.fetch),
    backend,
    secrets,
    storage,
    clipboard: memoryClipboard(),
    activeUrl: () => "https://github.com/login",
    now: time.now,
  });
  await controller.start();
  await controller.configure("https://vault.test");
  await controller.signUp("vault@example.com", MASTER_PASSWORD);
  assert.equal(controller.error, null);
  assert.equal(controller.phase, "unlocked");

  const calls: ExecCall[] = [];
  const exec: ExecFn = async (binary, args, execOptions) => {
    const call: ExecCall = { binary, args, options: execOptions };
    calls.push(call);
    if (options.handler) return options.handler(call);
    return { code: 0, stdout: "", stderr: "" };
  };
  const vfs = mockFs({
    "/opt/homebrew/bin/op": "",
    "/opt/homebrew/bin/bw": "",
    "/opt/homebrew/bin/pass-cli": "",
    "/usr/bin/open": "",
    ...(options.files ?? {}),
  });
  const manager = new IntegrationManager({
    controller,
    exec,
    fs: vfs.fs,
    secrets,
    storage,
    now: time.now,
    openUrl: options.openUrl,
    homeDir: "/Users/tester",
  });
  await manager.start();
  return { controller, manager, time, secrets, storage, calls, vfs, exec };
}

test("CLI allowlist, vetted directory resolution, deny-list guards, sanitization, and ProviderLane", async () => {
  assert.deepEqual([...ALLOWED_BINARIES], ["op", "bw", "pass-cli", "open"]);
  assert.ok(VETTED_DIRS.includes("/opt/homebrew/bin"));
  assert.ok(VETTED_DIRS.includes("~/.local/bin"));

  const vfs = mockFs({ "/Users/tester/.local/bin/pass-cli": "", "/usr/local/bin/bw": "" });
  assert.equal(await resolveBinary("pass-cli", vfs.fs, "/Users/tester"), "/Users/tester/.local/bin/pass-cli");
  assert.equal(await resolveBinary("bw", vfs.fs, "/Users/tester"), "/usr/local/bin/bw");
  assert.equal(await resolveBinary("op", vfs.fs, "/Users/tester"), null);
  assert.equal(await resolveBinary("curl", vfs.fs, "/Users/tester"), null);

  assert.equal(checkDeniedCommand("bash", ["-c", "echo hi"]).denied, true);
  assert.equal(checkDeniedCommand("open", ["-a", "Terminal"]).denied, true);
  assert.equal(checkDeniedCommand("open", ["-b", "com.apple.Passwords"]).denied, false);

  assert.equal(checkDeniedCommand("op", ["run", "--", "sh"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["--account", "my", "inject"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["read", "op://v/i/f", "-o/tmp/out"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["document", "get", "id", "--out-file=/tmp/x"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["read", "op://v/i/f"]).denied, false);
  assert.equal(checkDeniedCommand("op", ["--unknown-flag", "item", "list"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["item", "share", "abc"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["service-account", "create"]).denied, true);
  assert.equal(checkDeniedCommand("op", ["item", "list", "--categories", "Login", "--format", "json"]).denied, false);

  assert.equal(checkDeniedCommand("bw", ["serve"]).denied, true);
  assert.equal(checkDeniedCommand("bw", ["--nointeraction", "export"]).denied, true);
  assert.equal(checkDeniedCommand("bw", ["create", "attachment", "--file", "/etc/passwd"]).denied, true);
  assert.equal(checkDeniedCommand("bw", ["receive", "--output=/tmp/x"]).denied, true);
  assert.equal(checkDeniedCommand("bw", ["--bogus", "status"]).denied, true);
  assert.equal(checkDeniedCommand("bw", ["list", "items", "--nointeraction"]).denied, false);

  assert.equal(checkDeniedCommand("pass-cli", ["run", "--", "env"]).denied, true);
  assert.equal(checkDeniedCommand("pass-cli", ["--output=json", "ssh-agent"]).denied, true);
  assert.equal(checkDeniedCommand("pass-cli", ["--bad", "info"]).denied, true);
  assert.equal(checkDeniedCommand("pass-cli", ["vault", "list", "--output=json"]).denied, false);

  const dirty = "  Gi\u202etHub\u0000\u200b\nLogin  ";
  assert.equal(sanitizeText(dirty, 1024), "GitHubLogin");
  assert.equal(sanitizeText("abcdef", 4), "abcd");

  const lane = new ProviderLane();
  const order: string[] = [];
  const gate = deferred<void>();
  const first = lane.enqueue("op", async () => {
    order.push("start-1");
    await gate.promise;
    order.push("end-1");
    return 1;
  });
  const second = lane.enqueue("op", async () => {
    order.push("start-2");
    order.push("end-2");
    return 2;
  });
  await Promise.resolve();
  assert.deepEqual(order, ["start-1"]);
  gate.resolve();
  assert.deepEqual(await Promise.all([first, second]), [1, 2]);
  assert.deepEqual(order, ["start-1", "end-1", "start-2", "end-2"]);
});

test("1Password: incremental reveal, approval window quiet guard, create + read-back repair, deep links, and error classification", async () => {
  assert.equal(onepassword.classifyOpError("account is not signed in"), "locked");
  assert.equal(onepassword.classifyOpError("no accounts configured"), "signedOut");
  assert.equal(onepassword.classifyOpError("cannot connect to the 1Password app"), "appUnreachable");
  assert.equal(onepassword.classifyOpError("Error: unknown flag: --reveal"), "outdated");
  assert.equal(onepassword.classifyOpError("could not find item xyz"), "notFound");

  assert.equal(
    onepassword.buildOnePasswordDeepLink({
      accountUuid: "ACC123",
      vaultId: "VAULT1",
      itemId: "ITEM9",
      signInAddress: "https://my.1password.com/",
    }),
    "https://start.1password.com/open/i?a=ACC123&v=VAULT1&i=ITEM9&h=my.1password.com",
  );
  assert.equal(
    onepassword.buildOnePasswordDeepLink({
      accountUuid: "bad/id",
      vaultId: "VAULT1",
      itemId: "ITEM9",
      signInAddress: "my.1password.com",
    }),
    null,
  );

  let itemUpdatedAt = "2026-12-15T09:00:00Z";
  let itemPassword = "op-password-1";
  let repairAttempts = 0;
  let readBackCalls = 0;
  let otpFallbackCalls = 0;

  const { manager, controller, time, calls } = await setupHarness({
    handler(call) {
      assert.equal(call.options?.env?.OP_INTEGRATION_NAME, "Ardia");
      assert.equal(call.options?.env?.OP_INTEGRATION_ID, "ardia");
      assert.equal(call.options?.env?.OP_BIOMETRIC_UNLOCK_ENABLED, "true");
      const [cmd, sub, third] = call.args;
      if (cmd === "account" && sub === "list") {
        return {
          code: 0,
          stdout: JSON.stringify([{ account_uuid: "ACC123", email: "alice@1p.test", url: "https://my.1password.com" }]),
          stderr: "",
        };
      }
      if (cmd === "vault" && sub === "list") {
        return { code: 0, stdout: JSON.stringify([{ id: "VAULT1", name: "Personal", type: "PERSONAL" }]), stderr: "" };
      }
      if (cmd === "item" && sub === "list") {
        return {
          code: 0,
          stdout: JSON.stringify([
            {
              id: "ITEM1",
              title: "GitHub",
              additional_information: "octo",
              urls: [{ href: "https://github.com", primary: true }],
              vault: { id: "VAULT1", name: "Personal" },
              updated_at: itemUpdatedAt,
            },
            {
              id: "ITEM2",
              title: "OtpFallback",
              additional_information: "otpuser",
              urls: [{ href: "https://otp.example", primary: true }],
              vault: { id: "VAULT1", name: "Personal" },
              updated_at: "2026-12-15T08:00:00Z",
            },
          ]),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "get" && call.args.includes("--otp")) {
        otpFallbackCalls++;
        return { code: 0, stdout: `${VALID_TOTP_2}\n`, stderr: "" };
      }
      if (cmd === "item" && sub === "get" && third === "ITEM1") {
        return {
          code: 0,
          stdout: JSON.stringify({
            id: "ITEM1",
            title: "GitHub",
            category: "LOGIN",
            vault: { id: "VAULT1", name: "Personal" },
            updated_at: itemUpdatedAt,
            urls: [{ href: "https://github.com", primary: true }],
            fields: [
              { id: "username", type: "STRING", purpose: "USERNAME", value: "octo" },
              { id: "password", type: "CONCEALED", purpose: "PASSWORD", value: itemPassword },
              { id: "otp", type: "OTP", label: "one-time password", value: VALID_TOTP_URI },
            ],
          }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "get" && third === "ITEM2") {
        return {
          code: 0,
          stdout: JSON.stringify({
            id: "ITEM2",
            title: "OtpFallback",
            category: "LOGIN",
            vault: { id: "VAULT1", name: "Personal" },
            updated_at: "2026-12-15T08:00:00Z",
            urls: [{ href: "https://otp.example", primary: true }],
            fields: [
              { id: "username", type: "STRING", purpose: "USERNAME", value: "otpuser" },
              { id: "password", type: "CONCEALED", purpose: "PASSWORD", value: "otp-pass" },
              { id: "otp", type: "OTP", label: "one-time password", value: "" },
            ],
          }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "create") {
        return {
          code: 0,
          stdout: JSON.stringify({ id: "CREATED1", title: "NewSite", urls: [{ href: "https://newsite.test" }] }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "get" && third === "CREATED1") {
        readBackCalls++;
        const repaired = repairAttempts > 0;
        return {
          code: 0,
          stdout: JSON.stringify({
            id: "CREATED1",
            title: "NewSite",
            category: "LOGIN",
            vault: { id: "VAULT1", name: "Personal" },
            updated_at: "2026-12-15T10:05:00Z",
            urls: [{ href: "https://newsite.test" }],
            fields: [
              { id: "username", type: "STRING", purpose: "USERNAME", value: repaired ? "newuser" : "" },
              {
                id: "password",
                type: "CONCEALED",
                purpose: "PASSWORD",
                value: repaired ? "newpass123" : "",
                password_details: { strength: "STRONG" },
                entropy: 80,
              },
            ],
          }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "edit" && third === "CREATED1") {
        repairAttempts++;
        const body = JSON.parse(call.options?.stdin ?? "{}") as { fields: Record<string, unknown>[] };
        const pwField = body.fields.find((f) => f.purpose === "PASSWORD");
        assert.equal(pwField?.value, "newpass123");
        assert.equal("password_details" in (pwField ?? {}), false);
        assert.equal("entropy" in (pwField ?? {}), false);
        return { code: 0, stdout: JSON.stringify({ id: "CREATED1" }), stderr: "" };
      }
      return { code: 0, stdout: "", stderr: "" };
    },
  });

  const connected = await manager.connect("1password", { syncEnabled: true });
  assert.equal(connected.connected, true);
  assert.equal(connected.account, "alice@1p.test");
  assert.equal(connected.approvalExpiresAt, time.now() + onepassword.APPROVAL_SECONDS * 1000);

  const firstSync = await manager.syncProvider("1password");
  assert.equal(firstSync.added, 2);
  assert.equal(otpFallbackCalls, 1);

  const revealsBefore = calls.filter((c) => c.args[0] === "item" && c.args[1] === "get" && c.args.includes("--reveal")).length;
  assert.equal(revealsBefore, 2);

  const secondSync = await manager.syncProvider("1password");
  assert.equal(secondSync.added, 0);
  assert.equal(secondSync.updated, 0);
  assert.equal(secondSync.skipped, 2);
  const revealsAfterUnchanged = calls.filter((c) => c.args[0] === "item" && c.args[1] === "get" && c.args.includes("--reveal")).length;
  assert.equal(revealsAfterUnchanged, 2);

  itemUpdatedAt = "2026-12-15T10:02:00Z";
  itemPassword = "op-password-2";
  const thirdSync = await manager.syncProvider("1password");
  assert.equal(thirdSync.updated, 1);
  assert.equal(thirdSync.skipped, 1);
  const revealsAfterUpdate = calls.filter((c) => c.args[0] === "item" && c.args[1] === "get" && c.args.includes("--reveal")).length;
  assert.equal(revealsAfterUpdate, 3);
  const gh = controller.vault!.list().find((item) => item.data.title === "GitHub");
  assert.equal((gh?.data as Login).password, "op-password-2");

  time.advance(onepassword.APPROVAL_SECONDS * 1000 + 1000);
  const callsBeforeQuiet = calls.length;
  await assert.rejects(
    () => manager.syncProvider("1password", { interactive: false }),
    (err: unknown) => err instanceof ProviderError && err.code === "locked",
  );
  assert.equal(calls.length, callsBeforeQuiet);

  await manager.tick();
  assert.equal(calls.length, callsBeforeQuiet);

  await controller.save("login", { title: "NewSite", username: "newuser", password: "newpass123", urls: ["https://newsite.test"] });
  await manager.configure("1password", { autoPush: true });
  const pushSync = await manager.syncProvider("1password", { interactive: true });
  assert.equal(pushSync.pushed, 1);
  assert.equal(repairAttempts, 1);
  assert.equal(readBackCalls, 2);
});

test("Bitwarden: session in secrets only, 5-min sync throttle, URI match & reprompt filtering, and base64 create/edit", async () => {
  assert.equal(bitwarden.normalizeBitwardenServer("bitwarden.com"), "bitwarden.com");
  assert.equal(bitwarden.normalizeBitwardenServer("https://vault.bitwarden.eu/"), "https://vault.bitwarden.eu");
  assert.equal(bitwarden.normalizeBitwardenServer("https://bw.company.internal"), "https://bw.company.internal");
  assert.equal(bitwarden.normalizeBitwardenServer("http://localhost:8080"), "http://localhost:8080");
  assert.equal(bitwarden.normalizeBitwardenServer("http://evil.example"), null);
  assert.equal(bitwarden.normalizeBitwardenServer("https://user:pass@bw.example"), null);

  assert.equal(bitwarden.classifyBwError("Vault is locked."), "locked");
  assert.equal(bitwarden.classifyBwError("You are not logged in."), "signedOut");
  assert.equal(bitwarden.classifyBwError("Username or password is incorrect.", "", "login"), "wrongCredentials");
  assert.equal(bitwarden.classifyBwError("Invalid master password.", "", "unlock"), "wrongPassword");
  assert.equal(bitwarden.classifyBwError("Two-step login code is required.", "", "login"), "codeRequired");

  const guid1 = "11111111-1111-1111-1111-111111111111";
  const guid2 = "22222222-2222-2222-2222-222222222222";
  const guid3 = "33333333-3333-3333-3333-333333333333";
  const guid4 = "44444444-4444-4444-4444-444444444444";
  const guid5 = "55555555-5555-5555-5555-555555555555";
  const guidCreated = "66666666-6666-6666-6666-666666666666";

  let bwSyncCalls = 0;
  const captured: { created: Record<string, unknown> | null; edited: Record<string, unknown> | null } = {
    created: null,
    edited: null,
  };

  const { manager, controller, secrets, storage, time, calls, exec, vfs } = await setupHarness({
    handler(call) {
      assert.equal(call.options?.env?.BW_NOINTERACTION, "true");
      const [cmd, sub] = call.args;
      if (cmd === "login" && call.args.includes("--passwordenv")) {
        assert.equal(call.options?.env?.ARDIA_BW_PASSWORD, "bw-master-pw");
        return { code: 0, stdout: "Notice line\nsession-secret-token-xyz\n", stderr: "" };
      }
      if (cmd === "login" && call.args.includes("--apikey")) {
        assert.equal(call.options?.env?.BW_CLIENTID, "user.123");
        assert.equal(call.options?.env?.BW_CLIENTSECRET, "sec-456");
        return { code: 0, stdout: "Logged in via API key\n", stderr: "" };
      }
      if (cmd === "unlock") {
        assert.equal(call.options?.env?.ARDIA_BW_PASSWORD, "bw-master-pw");
        return { code: 0, stdout: "session-from-unlock\n", stderr: "" };
      }
      if (cmd === "status") {
        return {
          code: 0,
          stdout: JSON.stringify({
            status: call.options?.env?.BW_SESSION ? "unlocked" : "unauthenticated",
            serverUrl: "https://vault.bitwarden.com",
            userEmail: "bob@bw.test",
          }),
          stderr: "",
        };
      }
      if (cmd === "sync") {
        assert.equal(call.options?.env?.BW_SESSION, "session-secret-token-xyz");
        bwSyncCalls++;
        return { code: 0, stdout: "Syncing complete.\n", stderr: "" };
      }
      if (cmd === "list" && sub === "items") {
        return {
          code: 0,
          stdout: JSON.stringify([
            {
              id: guid1,
              type: 1,
              name: "GitLab",
              reprompt: 0,
              revisionDate: "2026-12-15T09:00:00.000Z",
              login: {
                username: "bob",
                password: "bw-password-1",
                totp: VALID_TOTP_URI,
                uris: [
                  { uri: "https://gitlab.com/users/sign_in", match: 0 },
                  { uri: "https://regex.skip", match: 4 },
                  { uri: "https://never.skip", match: 5 },
                ],
              },
            },
            {
              id: guid2,
              type: 1,
              name: "Reprompted",
              reprompt: 1,
              login: { username: "secret", password: "nope", uris: [{ uri: "https://reprompt.test", match: 1 }] },
            },
            {
              id: guid3,
              type: 1,
              name: "Deleted",
              deletedDate: "2026-12-01T00:00:00.000Z",
              login: { username: "gone", password: "gone", uris: [{ uri: "https://deleted.test", match: 1 }] },
            },
            {
              id: guid4,
              type: 1,
              name: "Archived",
              archivedDate: "2026-12-01T00:00:00.000Z",
              login: { username: "arch", password: "arch", uris: [{ uri: "https://archived.test", match: 1 }] },
            },
            {
              id: guid5,
              type: 2,
              name: "Secure Note",
              notes: "not a login",
            },
          ]),
          stderr: "",
        };
      }
      if (cmd === "get" && sub === "item") {
        return {
          code: 0,
          stdout: JSON.stringify({
            id: guid1,
            type: 1,
            name: "GitLab",
            reprompt: 0,
            login: {
              username: "bob",
              password: "bw-password-1",
              uris: [{ uri: "https://gitlab.com/users/sign_in", match: 0, uriChecksum: "abc-old-checksum" }],
            },
          }),
          stderr: "",
        };
      }
      if (cmd === "create" && sub === "item") {
        captured.created = JSON.parse(fromUtf8(fromBase64(call.options?.stdin ?? ""))) as Record<string, unknown>;
        return {
          code: 0,
          stdout: JSON.stringify({
            ...captured.created,
            id: guidCreated,
            revisionDate: "2026-12-15T10:01:00.000Z",
          }),
          stderr: "",
        };
      }
      if (cmd === "edit" && sub === "item") {
        captured.edited = JSON.parse(fromUtf8(fromBase64(call.options?.stdin ?? ""))) as Record<string, unknown>;
        return {
          code: 0,
          stdout: JSON.stringify({
            ...captured.edited,
            id: guid1,
            revisionDate: "2026-12-15T10:02:00.000Z",
          }),
          stderr: "",
        };
      }
      return { code: 0, stdout: "", stderr: "" };
    },
  });

  await manager.connect("bitwarden", {
    method: "password",
    email: "bob@bw.test",
    masterPassword: "bw-master-pw",
    twoStepMethod: "0",
    code: "123456",
    syncEnabled: true,
  });

  assert.equal(await secrets.get(bitwarden.BW_SESSION_SECRET_KEY), "session-secret-token-xyz");
  const persistedJson = JSON.stringify(await storage.get(PROVIDERS_STATE_KEY));
  assert.equal(persistedJson.includes("session-secret-token-xyz"), false);
  assert.equal(persistedJson.includes("bw-master-pw"), false);

  const first = await manager.syncProvider("bitwarden");
  assert.equal(first.added, 1);
  assert.equal(bwSyncCalls, 1);

  const imported = controller.vault!.list().find((item) => item.data.title === "GitLab");
  assert.ok(imported);
  const login = imported.data as Login;
  assert.deepEqual(login.urls, ["https://gitlab.com/users/sign_in"]);
  assert.equal(login.match, "site");
  assert.equal(login.totp, VALID_TOTP_URI);
  assert.equal(JSON.stringify(await storage.get(PROVIDERS_STATE_KEY)).includes("bw-password-1"), false);

  time.advance(60_000);
  await manager.syncProvider("bitwarden");
  assert.equal(bwSyncCalls, 1);

  time.advance(bitwarden.BW_SYNC_INTERVAL_MS);
  await manager.syncProvider("bitwarden");
  assert.equal(bwSyncCalls, 2);

  const bwDeps = { exec, fs: vfs.fs, secrets, now: time.now };
  const created = await bitwarden.createLogin(bwDeps, {
    title: "Linear",
    username: "bob@bw.test",
    password: "linear-pass",
    urls: ["https://linear.app"],
  });
  assert.equal(created.externalId, guidCreated);
  assert.equal(captured.created?.name, "Linear");

  const edited = await bitwarden.editLogin(bwDeps, guid1, {
    password: "bw-password-2",
    urls: ["https://gitlab.example.org"],
  });
  assert.equal(edited.password, "bw-password-2");
  const editedLoginObj = captured.edited?.login as { uris: Record<string, unknown>[] };
  const editedUris = editedLoginObj.uris;
  assert.equal("uriChecksum" in editedUris[0]!, false);
  assert.equal(editedUris[0]!.uri, "https://gitlab.example.org");

  await bitwarden.login(bwDeps, {
    method: "apiKey",
    clientId: "user.123",
    clientSecret: "sec-456",
    masterPassword: "bw-master-pw",
  });
  assert.equal(await secrets.get(bitwarden.BW_SESSION_SECRET_KEY), "session-from-unlock");
  assert.ok(calls.some((c) => c.args[0] === "login" && c.args.includes("--apikey")));

  await manager.disconnect("bitwarden");
  assert.equal(await secrets.get(bitwarden.BW_SESSION_SECRET_KEY), null);
});

test("Proton Pass: --show-secrets fallback to item view, autofill_urls Never filter, extra_fields TOTP, and proton.me host check", async () => {
  assert.equal(protonpass.classifyProtonError("Session is locked"), "sessionLock");
  assert.equal(protonpass.classifyProtonError("Requires an authenticated client"), "signedOut");
  assert.equal(protonpass.classifyProtonError("Missing extra password"), "extraPassword");
  assert.equal(protonpass.classifyProtonError("Invalid token"), "rejected");
  assert.equal(protonpass.classifyProtonError("Item not found"), "notFound");

  assert.equal(
    protonpass.extractApprovalUrl("Open https://account.proton.me/pass/cli?code=abc123. to approve"),
    "https://account.proton.me/pass/cli?code=abc123",
  );
  assert.equal(protonpass.extractApprovalUrl("Visit https://proton.me.evil.example/phish"), null);
  assert.equal(protonpass.extractApprovalUrl("Visit http://account.proton.me/insecure"), null);

  const openedUrls: string[] = [];
  let itemViewCalls = 0;
  const protonCaptured: { template: Record<string, unknown> | null } = { template: null };

  const { manager, controller, exec, vfs, time } = await setupHarness({
    openUrl: (url) => {
      openedUrls.push(url);
    },
    handler(call) {
      assert.equal(call.options?.env?.PROTON_PASS_NO_UPDATE_CHECK, "1");
      assert.equal(call.options?.env?.PROTON_PASS_DISABLE_TELEMETRY, "1");
      const [cmd, sub] = call.args;
      if (cmd === "login") {
        if (call.options?.env?.PROTON_PASS_PERSONAL_ACCESS_TOKEN) {
          return { code: 0, stdout: "Authenticated\n", stderr: "" };
        }
        return {
          code: 0,
          stdout: "Ignore https://evil.test/steal and open https://account.proton.me/login?token=ok\n",
          stderr: "",
        };
      }
      if (cmd === "info") {
        return { code: 0, stdout: JSON.stringify({ email: "carol@proton.me" }), stderr: "" };
      }
      if (cmd === "vault" && sub === "list") {
        return {
          code: 0,
          stdout: JSON.stringify({ vaults: [{ share_id: "SHARE_1", name: "Personal", owner: true }] }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "list") {
        if (call.args.includes("--show-secrets")) {
          return { code: 2, stdout: "", stderr: "error: unexpected argument '--show-secrets' found" };
        }
        return {
          code: 0,
          stdout: JSON.stringify({
            items: [
              {
                id: "ITEM_P1",
                state: "Active",
                modify_time: 1765790000,
                content: {
                  title: "Proton Mail",
                  note: "Recovery note",
                  extra_fields: [{ name: "2FA", content: { Totp: VALID_TOTP_URI } }],
                  content: {
                    Login: {
                      email: "carol@proton.me",
                      urls: ["https://mail.proton.me"],
                      autofill_urls: [
                        { url: "https://account.proton.me", mode: "Always" },
                        { url: "https://blocked.proton.me", mode: "Never" },
                      ],
                    },
                  },
                },
              },
            ],
          }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "view") {
        itemViewCalls++;
        return {
          code: 0,
          stdout: JSON.stringify({
            item: {
              id: "ITEM_P1",
              state: "Active",
              modify_time: 1765790000,
              content: {
                title: "Proton Mail",
                note: "Recovery note",
                extra_fields: [{ name: "2FA", content: { Totp: VALID_TOTP_URI } }],
                content: {
                  Login: {
                    email: "carol@proton.me",
                    password: "proton-secret-password",
                    urls: ["https://mail.proton.me"],
                    autofill_urls: [
                      { url: "https://account.proton.me", mode: "Always" },
                      { url: "https://blocked.proton.me", mode: "Never" },
                    ],
                  },
                },
              },
            },
          }),
          stderr: "",
        };
      }
      if (cmd === "item" && sub === "create") {
        protonCaptured.template = JSON.parse(call.options?.stdin ?? "{}") as Record<string, unknown>;
        return { code: 0, stdout: JSON.stringify({ item_id: "NEW_ITEM_99" }), stderr: "" };
      }
      return { code: 0, stdout: "", stderr: "" };
    },
  });

  await manager.connect("protonpass", { method: "browser", syncEnabled: true });
  assert.deepEqual(openedUrls, ["https://account.proton.me/login?token=ok"]);

  const synced = await manager.syncProvider("protonpass");
  assert.equal(synced.added, 1);
  assert.equal(itemViewCalls, 1);

  const item = controller.vault!.list().find((entry) => entry.data.title === "Proton Mail");
  assert.ok(item);
  const login = item.data as Login;
  assert.equal(login.username, "carol@proton.me");
  assert.equal(login.password, "proton-secret-password");
  assert.deepEqual(login.urls, ["https://mail.proton.me", "https://account.proton.me"]);
  assert.equal(login.totp, VALID_TOTP_URI);
  assert.equal(login.notes, "Recovery note");

  const protonDeps = { exec, fs: vfs.fs, now: time.now };
  const createdEmail = await protonpass.createLogin(protonDeps, {
    title: "Forum",
    username: "carol@example.com",
    password: "forum-password",
    urls: ["https://forum.example.com"],
  });
  assert.equal(createdEmail.externalId, "SHARE_1/NEW_ITEM_99");
  assert.equal(protonCaptured.template?.email, "carol@example.com");
  assert.equal(protonCaptured.template?.username, undefined);

  await protonpass.createLogin(protonDeps, {
    title: "HandleSite",
    username: "carol_handle",
    password: "handle-password",
    urls: ["https://handle.example.com"],
  });
  assert.equal(protonCaptured.template?.username, "carol_handle");
  assert.equal(protonCaptured.template?.email, undefined);
});

test("Apple Passwords CSV: RFC-4180 parsing, aliases, round-trip export, dedup, watched sync, delete-after-import, and open app", async () => {
  const appleCsv = [
    "\uFEFFTitle,URL,Username,Password,Notes,OTPAuth",
    `"GitHub","https://github.com, https://gist.github.com","octo","=pass""123","Line 1`,
    `Line 2, with ""quotes""","${VALID_TOTP_URI}"`,
    `EmptyTotp,https://example.com,alice,pw456,note,not-valid-totp`,
  ].join("\r\n");

  const parsedApple = parsePasswordsCsv(appleCsv, 1700000000000);
  assert.equal(parsedApple.logins.length, 2);
  assert.equal(parsedApple.logins[0]!.title, "GitHub");
  assert.deepEqual(parsedApple.logins[0]!.urls, ["https://github.com", "https://gist.github.com"]);
  assert.equal(parsedApple.logins[0]!.password, '=pass"123');
  assert.equal(parsedApple.logins[0]!.notes, 'Line 1\nLine 2, with "quotes"');
  assert.equal(parsedApple.logins[0]!.totp, VALID_TOTP_URI);
  assert.equal(parsedApple.logins[1]!.totp, undefined);

  const bitwardenCsv = [
    "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp",
    `,0,login,Stripe,billing note,,0,https://dashboard.stripe.com,founder@co.test,stripe-pw,${VALID_TOTP_2}`,
    `,0,note,WiFi Key,secret note,,0,,,,`,
  ].join("\n");
  const parsedBw = parsePasswordsCsv(bitwardenCsv);
  assert.equal(parsedBw.logins.length, 1);
  assert.equal(parsedBw.skipped, 1);
  assert.equal(parsedBw.logins[0]!.title, "Stripe");
  assert.equal(parsedBw.logins[0]!.totp, VALID_TOTP_2);

  const chromeCsv = "name,url,username,password,note\nReddit,https://reddit.com,u1,p1,fun\n";
  assert.equal(parsePasswordsCsv(chromeCsv).logins[0]!.title, "Reddit");

  const firefoxCsv = "url,username,password\nhttps://mozilla.org,fox,fpass\n";
  assert.equal(parsePasswordsCsv(firefoxCsv).logins[0]!.title, "mozilla.org");

  const exported = formatApplePasswordsCsv([
    {
      title: "=FormulaTitle",
      urls: ["https://github.com", "https://gist.github.com"],
      username: "octo",
      password: '=pass"123',
      notes: 'Line 1\nLine 2, "quoted"',
      totp: VALID_TOTP_URI,
    },
  ]);
  const roundTripped = parsePasswordsCsv(exported);
  assert.equal(roundTripped.logins.length, 1);
  assert.equal(roundTripped.logins[0]!.title, "'=FormulaTitle");
  assert.equal(roundTripped.logins[0]!.password, '=pass"123');
  assert.deepEqual(roundTripped.logins[0]!.urls, ["https://github.com", "https://gist.github.com"]);
  assert.equal(roundTripped.logins[0]!.notes, 'Line 1\nLine 2, "quoted"');
  assert.equal(roundTripped.logins[0]!.totp, VALID_TOTP_URI);

  const watchPath = "/Users/tester/Passwords.csv";
  const shredPath = "/Users/tester/ExportToDelete.csv";
  const { manager, controller, vfs, calls } = await setupHarness({
    files: {
      [watchPath]: "Title,URL,Username,Password,Notes,OTPAuth\nAcme,https://acme.test,alice,pw-v1,,\n",
      [shredPath]: "Title,URL,Username,Password,Notes,OTPAuth\nShredMe,https://shred.test,bob,pw-shred,,\n",
    },
  });

  await manager.openApplePasswordsApp();
  assert.ok(calls.some((c) => c.binary.endsWith("/open") && c.args[0] === "-b" && c.args[1] === "com.apple.Passwords"));

  let directOpenArgs: string[] = [];
  await openApplePasswordsApp(async (_bin, args) => {
    directOpenArgs = args;
    return { code: 0, stdout: "", stderr: "" };
  });
  assert.deepEqual(directOpenArgs, ["-b", "com.apple.Passwords"]);

  await manager.connect("apple-passwords", { csvPath: watchPath, syncEnabled: true });
  assert.equal(controller.vault!.list().length, 1);

  const reimport = await manager.importAppleCsv("Title,URL,Username,Password,Notes,OTPAuth\nAcme,https://acme.test,alice,pw-v1,,\n");
  assert.equal(reimport.added, 0);
  assert.equal(reimport.updated, 0);
  assert.equal(reimport.skipped, 1);
  assert.equal(controller.vault!.list().length, 1);

  const watchSynced = deferred<void>();
  const unsubWatch = manager.subscribe(() => {
    if (controller.vault!.list().length === 2) watchSynced.resolve();
  });
  vfs.files.set(watchPath, "Title,URL,Username,Password,Notes,OTPAuth\nAcme,https://acme.test,alice,pw-v2,,\nNewOne,https://newone.test,zoe,pw-z,,\n");
  vfs.triggerChange(watchPath);
  await watchSynced.promise;
  unsubWatch();
  const acme = controller.vault!.list().find((item) => item.data.title === "Acme");
  assert.equal((acme?.data as Login).password, "pw-v2");
  assert.equal(controller.vault!.list().length, 2);

  const exportedFromVault = manager.exportAppleCsv();
  assert.ok(exportedFromVault.startsWith("Title,URL,Username,Password,Notes,OTPAuth\r\n"));
  assert.ok(exportedFromVault.includes("https://acme.test"));

  const shredSummary = await manager.importAppleCsv(vfs.files.get(shredPath)!, {
    csvPath: shredPath,
    deleteAfterImport: true,
  });
  assert.equal(shredSummary.added, 1);
  assert.equal(vfs.files.has(shredPath), false);
  assert.ok(vfs.removed.includes(shredPath));
  manager.dispose();
});

test("Sync engine: anti-wipe circuit breaker, cross-provider dedup, and lock-epoch cancellation", async () => {
  assert.equal(looksWiped(6, 4), true);
  assert.equal(looksWiped(6, 3), false);
  assert.equal(looksWiped(10, 5), false);
  assert.equal(looksWiped(10, 6), true);

  let protonItems = Array.from({ length: 6 }, (_, index) => ({
    id: `ITEM_${index + 1}`,
    state: "Active",
    modify_time: 1765790000,
    content: {
      title: `Site ${index + 1}`,
      extra_fields: [],
      content: {
        Login: {
          username: `user${index + 1}@example.com`,
          password: `pass-${index + 1}`,
          urls: [`https://site${index + 1}.example.com`],
        },
      },
    },
  }));

  const slowGate = deferred<void>();
  const listStarted = deferred<void>();
  let holdNextList = false;

  const { manager, controller, storage } = await setupHarness({
    async handler(call) {
      const [cmd, sub] = call.args;
      if (cmd === "info") return { code: 0, stdout: JSON.stringify({ email: "dave@proton.me" }), stderr: "" };
      if (cmd === "vault" && sub === "list") {
        return { code: 0, stdout: JSON.stringify({ vaults: [{ share_id: "SHARE_A", name: "Personal", owner: true }] }), stderr: "" };
      }
      if (cmd === "item" && sub === "list") {
        if (holdNextList) {
          holdNextList = false;
          listStarted.resolve();
          await slowGate.promise;
        }
        return { code: 0, stdout: JSON.stringify({ items: protonItems }), stderr: "" };
      }
      return { code: 0, stdout: "", stderr: "" };
    },
  });

  await manager.connect("protonpass", { syncEnabled: true });
  const initial = await manager.syncProvider("protonpass");
  assert.equal(initial.added, 6);
  assert.equal(controller.vault!.list().length, 6);

  const csvOverlap = "Title,URL,Username,Password,Notes,OTPAuth\nSite 1 Updated,https://site1.example.com/login,USER1@EXAMPLE.COM,pass-1,,\n";
  const dedup = await manager.importAppleCsv(csvOverlap);
  assert.equal(dedup.added, 0);
  assert.equal(controller.vault!.list().length, 6);

  protonItems = [protonItems[0]!];
  const wipeAttempt = await manager.syncProvider("protonpass");
  assert.equal(wipeAttempt.removed, 0);
  assert.ok(wipeAttempt.warning && wipeAttempt.warning.includes("5 of 6"));
  assert.equal(controller.vault!.list().length, 6);

  protonItems = [
    ...Array.from({ length: 5 }, (_, index) => ({
      id: `ITEM_${index + 1}`,
      state: "Active",
      modify_time: 1765790000,
      content: {
        title: `Site ${index + 1}`,
        extra_fields: [],
        content: {
          Login: {
            username: `user${index + 1}@example.com`,
            password: `pass-${index + 1}`,
            urls: [`https://site${index + 1}.example.com`],
          },
        },
      },
    })),
  ];
  const smallRemoval = await manager.syncProvider("protonpass");
  assert.equal(smallRemoval.removed, 1);
  assert.equal(smallRemoval.warning, null);
  assert.equal(controller.vault!.list().length, 5);

  const ledgerBeforeLock = JSON.stringify(await storage.get(PROVIDERS_STATE_KEY));
  holdNextList = true;
  protonItems.push({
    id: "ITEM_LATE",
    state: "Active",
    modify_time: 1765799999,
    content: {
      title: "Should Not Write",
      extra_fields: [],
      content: {
        Login: {
          username: "late@example.com",
          password: "late-password",
          urls: ["https://late.example.com"],
        },
      },
    },
  });
  const inflight = manager.syncProvider("protonpass");
  await listStarted.promise;
  controller.lock();
  slowGate.resolve();
  await assert.rejects(() => inflight, LockedError);
  assert.equal(JSON.stringify(await storage.get(PROVIDERS_STATE_KEY)), ledgerBeforeLock);
  await controller.unlock(MASTER_PASSWORD);
  assert.equal(controller.vault!.list().some((item) => item.data.title === "Should Not Write"), false);
});
