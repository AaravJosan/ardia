import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { extname, join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const repo = fileURLToPath(new URL("../../../", import.meta.url));
const folders = [
  "crates/ardia-engine/src/macos",
  "engine/ardiacore/src/ardia/core",
  "engine/chromium/src/chrome/browser/ardia",
];
const commandLayerHelpers = new Set(["shortcut_characters.mm", "ac_extension_shortcuts.mm"]);
const extensions = new Set([".m", ".mm", ".cc", ".h"]);

const stripComments = (text) => {
  let out = "";
  let at = 0;
  while (at < text.length) {
    const two = text.slice(at, at + 2);
    if (two === "//") {
      while (at < text.length && text[at] !== "\n") at += 1;
    } else if (two === "/*") {
      at += 2;
      while (at < text.length && text.slice(at, at + 2) !== "*/") {
        if (text[at] === "\n") out += "\n";
        at += 1;
      }
      at = Math.min(at + 2, text.length);
    } else if (text[at] === '"') {
      out += '"';
      at += 1;
      while (at < text.length && text[at] !== '"') {
        if (text[at] === "\\" && at + 1 < text.length) {
          out += "\\";
          at += 1;
        }
        out += text[at];
        at += 1;
      }
      if (at < text.length) {
        out += '"';
        at += 1;
      }
    } else if (text[at] === "'" && text[at + 2] === "'") {
      out += text.slice(at, at + 3);
      at += 3;
    } else if (text[at] === "'" && text[at + 1] === "\\" && text[at + 3] === "'") {
      out += text.slice(at, at + 4);
      at += 4;
    } else {
      out += text[at];
      at += 1;
    }
  }
  return out;
};

const readsTheLayoutsOwnLetters = (line) =>
  line.includes(".charactersIgnoringModifiers") || line.includes(" charactersIgnoringModifiers]");

const sources = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return sources(path);
    return extensions.has(extname(entry.name)) ? [path] : [];
  });

test("the comment stripper keeps strings and character literals and drops comments", () => {
  const stripped = stripComments(
    "// a.charactersIgnoringModifiers\nkeep(\"a // b\"); /* [e charactersIgnoringModifiers]\n*/ keep('\"');\nend",
  );
  assert.ok(!stripped.includes("charactersIgnoringModifiers"));
  assert.ok(stripped.includes('keep("a // b");'));
  assert.ok(stripped.includes("keep('\"');"));
  assert.equal(stripped.split("\n").length, 4);
});

test("the matcher sees both ways a native source reads the layout's own letters", () => {
  assert.ok(readsTheLayoutsOwnLetters("if ([event.charactersIgnoringModifiers isEqualToString:@\"w\"]) {"));
  assert.ok(readsTheLayoutsOwnLetters("NSString *key = [event charactersIgnoringModifiers];"));
  assert.ok(!readsTheLayoutsOwnLetters("NSString *key = ardia_shortcut::Characters(event);"));
});

test("no Mac shortcut matcher reads the layout's own letters", () => {
  const offenders = [];
  for (const folder of folders) {
    const files = sources(join(repo, folder)).sort();
    assert.ok(files.length > 0, `${folder} holds no native sources to scan`);
    for (const file of files) {
      if (commandLayerHelpers.has(file.split("/").pop())) continue;
      stripComments(readFileSync(file, "utf8"))
        .split("\n")
        .forEach((line, index) => {
          if (readsTheLayoutsOwnLetters(line)) {
            offenders.push(`${relative(repo, file)}:${index + 1}: ${line.trim()}`);
          }
        });
    }
  }
  assert.deepEqual(
    offenders,
    [],
    "NSEvent.charactersIgnoringModifiers is Cyrillic on the Russian layout, so it never matches a Latin shortcut. Read keys through ardia_shortcut::Characters (the bridge) or ShortcutCharacters (ArdiaCore)",
  );
});
