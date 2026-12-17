#!/usr/bin/env node
// Runs the oughta binary from the platform package npm installed (no download, no install
// scripts).
"use strict";

const { spawnSync } = require("child_process");
const path = require("path");

const key = `${process.platform}-${process.arch}`;
const supported = ["linux-x64", "linux-arm64", "darwin-x64", "darwin-arm64", "win32-x64", "win32-arm64"];
if (!supported.includes(key)) {
  console.error(`oughta: no prebuilt binary for ${key}. Install with: cargo install oughta`);
  process.exit(1);
}

let dir;
try {
  dir = path.dirname(require.resolve(`@oughta/${key}/package.json`));
} catch {
  console.error(
    `oughta: the package @oughta/${key} is missing. Reinstall without --no-optional / --omit=optional.`
  );
  process.exit(1);
}

const exe = path.join(dir, "bin", process.platform === "win32" ? "oughta.exe" : "oughta");
const result = spawnSync(exe, process.argv.slice(2), { stdio: "inherit" });
if (result.error) {
  console.error(`oughta: couldn't run ${exe}: ${result.error.message}`);
  process.exit(1);
}
process.exit(result.status === null ? 1 : result.status);
