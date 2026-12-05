import { parentPort } from "node:worker_threads";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const wasm = require("./wasm/k1_sim_wasm.cjs");

parentPort.on("message", (msg) => {
  if (msg.type === "start") {
    wasm.start_game(msg.map, msg.seed, JSON.stringify(msg.slots));
    parentPort.postMessage({ type: "ready" });
    return;
  }
  if (msg.type === "cmd") {
    try { wasm.command(msg.player, JSON.stringify(msg.cmd)); } catch {}
    return;
  }
  if (msg.type === "tick") {
    wasm.step();
    const snaps = [];
    for (let i = 0; i < msg.players; i++) snaps.push(wasm.snapshot_for(i));
    parentPort.postMessage({ type: "snaps", snaps });
  }
});
