export const realWorldBench = {
  date: "2026-12-14",
  model: "Gemini 4 Neon High",
  tasks: 25,
  sharedPasses: 12,
  results: [
    { name: "Ardia CLI", passes: 16, score: 79.9, tokens: 150900, timeouts: 0 },
    { name: "Ego Lite", passes: 13, score: 73.7, tokens: 195600, timeouts: 1 },
  ],
  shared: { fewerTokens: 27.3, lowerMedianTime: 22.2 },
} as const;
