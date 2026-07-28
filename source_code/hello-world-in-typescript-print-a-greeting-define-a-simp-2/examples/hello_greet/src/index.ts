/**
 * index.ts
 *
 * Entry point that imports the typed greet function and logs a greeting
 * to the console. Run with: npx ts-node src/index.ts
 */

import { greet } from "./hello_greet";

// Call greet with "World" and print the result
const message: string = greet("World");
console.log(message); // Hello, World!
