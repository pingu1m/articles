import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    // Discover files ending in _test.ts (in addition to the default *.test.ts)
    include: ["src/**/*_test.ts", "src/**/*.test.ts", "src/**/*.spec.ts"],
  },
});
