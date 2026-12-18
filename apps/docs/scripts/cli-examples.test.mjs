import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

const apps = join(import.meta.dirname, "../..");
const read = (path) => readFileSync(join(apps, path), "utf8").replaceAll("\r\n", "\n");
const reference = read("docs/docs/cli/reference.mdx");
const commands = new Map();
const parents = new Set();
for (const section of reference.split(/^#{2,3} (?=ardia\b)/m).slice(1)) {
  const [name, ...lines] = section.split("\n");
  const usage = lines.flatMap((line) => {
    if (line.startsWith("ardia ")) return [line];
    if (line.startsWith("| `")) return [line.split("|")[1]];
    return [];
  }).join("\n");
  commands.set(name, new Set(usage.match(/(?<![\w-])--?[a-z][\w-]*/g)));
  if (name.includes(" ")) parents.add(name.slice(0, name.lastIndexOf(" ")));
}

function checkCommand(example) {
  const words = example.match(/'[^']*'|"[^"]*"|\S+/g);
  let name = words.shift();
  while (commands.has(name + " " + words[0])) name += " " + words.shift();
  if (parents.has(name) && /^[a-z]/.test(words[0] ?? "")) return [`unknown command ${name} ${words[0]}`];

  const problems = [];
  for (const word of words) {
    if (word === "--" || /^(?:#|\||&&|>|<<)/.test(word)) break;
    const flag = word.split("=")[0];
    if (!/^--?[a-z]/.test(flag) || flag === "--help" || flag === "-h") continue;
    if (commands.get(name).has(flag)) continue;
    if (name.startsWith("ardia browse ") && commands.get("ardia browse").has(flag)) continue;
    problems.push(`${name} does not take ${flag}`);
  }
  return problems;
}

function scriptProblems(scripts) {
  const options = { target: ts.ScriptTarget.ESNext, types: [], noEmit: true, skipLibCheck: true };
  const host = ts.createCompilerHost(options);
  const source = [
    "declare function read(urls: string | string[]): Promise<{url: string, title: string, text: string, error?: string}[]>;",
    ...scripts.map((code) => `(async (page, browse, state, log, sleep) => {\n${code}\n});`),
  ].join("\n");
  const file = ts.createSourceFile("examples.ts", source, options.target);
  const getSourceFile = host.getSourceFile;
  host.getSourceFile = (name, ...args) => (name === file.fileName ? file : getSourceFile(name, ...args));
  const program = ts.createProgram([file.fileName], options, host);
  return ts.getPreEmitDiagnostics(program, file).map((error) => {
    const { line } = file.getLineAndCharacterOfPosition(error.start);
    return `${source.split("\n")[line]}: ${ts.flattenDiagnosticMessageText(error.messageText, " ")}`;
  });
}

function* examples(text) {
  const commandPattern = /(?:^\s*|`|<code>|&& |\$\()(ardia (?:'[^']*'|"(?:\\.|[^"\\])*"|[^'"`])*?)(?=`|<\/code>|\s+(?:&& |#)|$)/g;
  const lines = text.replace(/\\\n\s*/g, " ").replaceAll("\\`", "`").split("\n");
  for (const [index, line] of lines.entries()) {
    const card = line.match(/^\s*command:\s*("ardia .*"),?$/);
    const source = card ? JSON.parse(card[1]) : line;
    for (const match of source.matchAll(commandPattern)) {
      const command = match[1].replace(/\)$/, "");
      const heredoc = command.match(/<<['"]?(\w+)/);
      let body;
      if (heredoc) {
        const end = lines.findIndex((line, i) => i > index && line.trim() === heredoc[1]);
        assert.ok(end > index, `missing ${heredoc[1]} for ${command}`);
        body = lines.slice(index + 1, end).join("\n");
        if (command.startsWith("ardia browse batch")) {
          for (const step of body.split("\n")) {
            if (step.trim() && !step.trim().startsWith("#")) yield { command: "ardia browse " + step.trim(), index };
          }
        }
      }
      const script = command.startsWith("ardia browse script ") ? body ?? command.match(/(['"])(.*)\1/)?.[2] : undefined;
      yield { command, index, script };
    }
  }
}

test("published CLI examples use Command Line 0.7.0 commands, flags and script helpers", () => {
  const problems = [];
  const scripts = [];
  for (const path of globSync(["docs/docs/**/*.mdx", "site/src/**/*.{astro,ts,md}"], { cwd: apps })) {
    if (path.endsWith(".test.ts") || path.includes("release-notes")) continue;
    const text = path.endsWith("reference.mdx") ? reference.replace(/^```text\n[\s\S]*?^```/gm, "") : read(path);
    if (/`withTabs?\b/.test(text)) problems.push(`${path}: use read or browse instead of withTab or withTabs`);
    for (const { command, index, script } of examples(text)) {
      for (const problem of checkCommand(command)) problems.push(`${path}:${index + 1}: ${problem}`);
      if (script) scripts.push(script);
    }
  }
  assert.deepEqual([...problems, ...scriptProblems(scripts)], []);
});

test("script examples reject newer flags independently", () => {
  for (const flag of ["--close", "-e"]) {
    assert.equal(checkCommand(`ardia browse script ${flag} "return 1"`).length, 1);
  }
});

test("quoted scripts keep template literals and validate helpers after them", () => {
  const code = 'const x = `hi`; return withTab("https://example.com", p => p.title())';
  const [example] = examples(`ardia browse script '${code}'  # check the page's title`);
  assert.equal(example.script, code);
  assert.match(scriptProblems([example.script]).join("\n"), /Cannot find name 'withTab'/);
});

test("the links example closes its own tab when navigation fails", async () => {
  const { script } = [...examples(read("docs/docs/cli/browse.mdx"))].find(({ script }) => script?.includes("developer.mozilla.org"));
  const calls = [];
  const goto = async () => {
    throw new Error("navigation failed");
  };
  const browse = async (...args) => {
    calls.push(args);
    if (args[1] === "new" && args[2]) await goto();
    return { data: { tabId: "t2" } };
  };
  await assert.rejects(runInNewContext(`(async () => {\n${script}\n})()`, { page: { goto }, browse }), /navigation failed/);
  assert.deepEqual(calls, [["tab", "new"], ["tab", "close", "t2"]]);
});

test("the site and the CLI quick start give the same title command", () => {
  const title = [...examples(read("site/src/pages/cli.astro"))].find(({ script }) => script);
  assert.ok(title);
  assert.ok(read("docs/docs/cli/index.mdx").split("\n").includes(title.command));
});
