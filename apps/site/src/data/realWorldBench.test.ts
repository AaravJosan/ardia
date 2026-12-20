import assert from "node:assert/strict";
import { test } from "node:test";
import { realWorldBench as bench } from "./realWorldBench.ts";

test("live results pair each CLI run with its measured competitor and flag incomplete billing", () => {
  const [neon, sol] = bench.runs;
  assert.match(neon.model, /Neon/);
  assert.match(sol.model, /Sol/);
  assert.deepEqual(neon.results.map(r => [r.name, r.passes]), [["Ardia CLI", 16], ["Ego Lite", 13]]);
  assert.deepEqual(sol.results.map(r => [r.name, r.passes]), [["Ardia CLI", 15], ["Aside", 12]]);
  for (const run of bench.runs) {
    const [ardia, other] = run.results;
    assert.ok(ardia.passes + other.passes - run.sharedPasses <= bench.tasks);
    for (const row of run.results) {
      assert.ok(run.sharedPasses <= row.passes && row.score >= (row.passes * 100) / bench.tasks && row.score <= 100);
      assert.ok(row.tokens > 0);
      assert.equal(row.lowerBound, row.name === "Ego Lite");
    }
  }
});
