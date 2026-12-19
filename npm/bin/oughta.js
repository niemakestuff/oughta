#!/usr/bin/env node
// Runs the oughta binary from the platform package npm installed (no download, no install
// scripts). Its own failures exit 2, an error, as oughta's do: 1 would say a check didn't pass.
"use strict";

const { spawn } = require("child_process");
const os = require("os");
const path = require("path");

const key = `${process.platform}-${process.arch}`;
const supported = ["linux-x64", "linux-arm64", "darwin-x64", "darwin-arm64", "win32-x64", "win32-arm64"];
if (!supported.includes(key)) {
  console.error(`oughta: no prebuilt binary for ${key}. Install with: cargo install oughta`);
  process.exit(2);
}

let dir;
try {
  dir = path.dirname(require.resolve(`@oughta/${key}/package.json`));
} catch {
  console.error(
    `oughta: the package @oughta/${key} is missing. Reinstall without --no-optional / --omit=optional.`
  );
  process.exit(2);
}

const exe = path.join(dir, "bin", process.platform === "win32" ? "oughta.exe" : "oughta");
const child = spawn(exe, process.argv.slice(2), { stdio: "inherit" });
// Pass signals on rather than exiting and leaving oughta running: it stops cleanly on them. On
// Windows, Ctrl-C and Ctrl-Break (SIGBREAK) reach oughta itself, and kill() would end it at once.
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP", "SIGBREAK"]) {
  process.on(signal, () => {
    if (process.platform !== "win32") child.kill(signal);
  });
}
child.on("error", (error) => {
  console.error(`oughta: couldn't run ${exe}: ${error.message}`);
  process.exit(2);
});
// Ended by a signal: 128 plus its number, as a shell reports it (130 for SIGINT, like oughta's own
// exit when interrupted). 1 would say a check didn't pass.
child.on("exit", (code, signal) =>
  process.exit(code === null ? 128 + os.constants.signals[signal] : code)
);
