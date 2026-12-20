export const realWorldBench = {
  tasks: 25,
  runs: [
    {
      model: "Gemini 4 Neon High",
      sharedPasses: 12,
      results: [
        { name: "Ardia CLI", passes: 16, score: 79.9, tokens: 150900, lowerBound: false },
        { name: "Ego Lite", passes: 13, score: 73.7, tokens: 195600, lowerBound: true },
      ],
    },
    {
      model: "GPT-6.2 Sol High",
      sharedPasses: 11,
      results: [
        { name: "Ardia CLI", passes: 15, score: 81, tokens: 109000, lowerBound: false },
        { name: "Aside", passes: 12, score: 83.4, tokens: 129400, lowerBound: false },
      ],
    },
  ],
} as const;
