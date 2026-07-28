// vitest.config.js
// Custom Vitest configuration for the greet_test example.
//
// The example file is intentionally named `greet_test.js` (not
// `greet_test.test.js`) to mirror the naming convention used in languages
// like Go, where the test file IS the test.  We tell Vitest to include
// it explicitly via a custom `include` glob.

import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    // Match files ending in _test.js in addition to the default patterns
    // so that `greet_test.js` is picked up as a test file.
    include: ["**/*_test.js", "**/*.{test,spec}.?(c|m)[jt]s?(x)"],
  },
});
