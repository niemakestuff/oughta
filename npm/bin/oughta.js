#!/usr/bin/env node
// Runs the oughta binary from the platform package npm installed (no download, no install
// scripts).
"use strict";

const { spawn } = require("child_process");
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
const child = spawn(exe, process.argv.slice(2), { stdio: "inherit" });
// Pass signals on rather than exiting and leaving oughta running: it stops cleanly on them. On
// Windows, Ctrl-C reaches oughta itself, and kill() would end it at once.
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(signal, () => {
    if (process.platform !== "win32") child.kill(signal);
  });
}
child.on("error", (error) => {
  console.error(`oughta: couldn't run ${exe}: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code) => process.exit(code === null ? 1 : code));
