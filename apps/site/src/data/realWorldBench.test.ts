import assert from "node:assert/strict";
import { test } from "node:test";
import { realWorldBench as run } from "./realWorldBench.ts";

test("the two live benchmark series share a task set and report the timed-out total as a lower bound", () => {
  const [ardia, ego] = run.results;
  assert.equal(ardia.passes + ego.passes - run.sharedPasses, 17);
  assert.equal(ardia.passes - run.sharedPasses, 4);
  assert.equal(ego.passes - run.sharedPasses, 1);
  assert.equal(ardia.timeouts, 0);
  assert.equal(ego.timeouts, 1);
  for (const row of run.results) {
    assert.ok(row.passes <= run.tasks && row.score >= (row.passes * 100) / run.tasks && row.score <= 100);
    assert.ok(row.tokens > 0);
  }
});
