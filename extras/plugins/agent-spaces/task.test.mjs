import assert from "node:assert/strict";
import test from "node:test";
import { Task } from "./src/task.ts";

const scope = { windowId: "window", profile: "personal" };
const plan = { title: "Read", sources: ["one", "two"].map(label => ({ label, url: "https://example.org/" + label })) };

function fixture(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const tabs = [{ ...scope, id: "user" }];
  const activations = [];
  const host = {
    list: () => tabs,
    async open(url, options) {
      assert.deepEqual(options, { ...scope, background: true });
      const id = String(tabs.length);
      tabs.push({ ...scope, id, url });
      return id;
    },
    async activate(id) {
      activations.push(id);
    },
  };
  const create = () => new Task(plan, scope, host, () => {});
  return { tabs, activations, host, create };
}

test("a collapsed task continues while its neighbor stops", async t => {
  const { tabs, activations, create } = fixture(t);
  const first = create();
  const second = create();
  await Promise.all([first.step(), second.step()]);
  first.collapsed = true;
  second.stop();
  t.mock.timers.tick(4000);
  await Promise.resolve();
  assert.equal(first.status, "Ready");
  assert.equal(second.status, "Stopped");
  assert.deepEqual(first.available().map(page => page.id), ["1", "3"]);
  assert.equal(tabs.length, 4);
  assert.deepEqual(activations, []);
});

test("take over activates only the task tab and cancels queued opens", async t => {
  const { create, tabs, activations } = fixture(t);
  const task = create();
  await task.step();
  await task.takeOver();
  t.mock.timers.tick(8000);
  assert.equal(task.status, "Yours");
  assert.deepEqual(activations, ["1"]);
  assert.equal(tabs.length, 2);
});

test("closed and moved tabs never fall back to a personal tab", async t => {
  const { create, tabs, activations } = fixture(t);
  const task = create();
  await task.step();
  tabs[1].profile = "other";
  assert.deepEqual(task.available(), []);
  tabs.pop();
  await task.takeOver();
  assert.equal(task.status, "Tab unavailable");
  assert.deepEqual(activations, []);
});

test("stop wins against an outstanding open", async t => {
  const { create, tabs } = fixture(t);
  const task = create();
  const pending = task.step();
  task.stop();
  await pending;
  t.mock.timers.tick(8000);
  assert.equal(task.status, "Stopped");
  assert.equal(tabs.length, 2);
});

test("a refused open ends the task", async t => {
  const { host, create } = fixture(t);
  host.open = async () => null;
  const task = create();
  await task.step();
  assert.equal(task.status, "Open failed");
});
