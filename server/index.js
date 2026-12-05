import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { WebSocketServer } from "ws";
import { Worker } from "node:worker_threads";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const dist = path.join(root, "client", "dist");
const port = Number(process.env.PORT || 8787);
const started = Date.now();

const MAPS = {
  ridge: 2,
  basins: 2,
  triad: 3,
  crossroads: 4,
  ashring: 8,
};

const rooms = new Map();
let nextRoom = 1;

function code() {
  const alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
  let s = "";
  for (let i = 0; i < 4; i++) s += alphabet[Math.floor(Math.random() * alphabet.length)];
  return s;
}

function send(ws, obj) {
  if (ws && ws.readyState === 1) ws.send(JSON.stringify(obj));
}

function broadcast(room, obj) {
  for (const slot of room.slots) send(slot.ws, obj);
}

function roomView(room) {
  return {
    type: "room",
    code: room.code,
    map: room.map,
    speed: room.speed,
    host: room.host,
    started: room.started,
    slots: room.slots.map((s, i) => ({
      i,
      kind: s.kind,
      race: s.race,
      team: s.team,
      difficulty: s.difficulty,
      name: s.name,
      connected: !!s.ws,
    })),
  };
}

function mime(file) {
  if (file.endsWith(".html")) return "text/html";
  if (file.endsWith(".js")) return "text/javascript";
  if (file.endsWith(".css")) return "text/css";
  if (file.endsWith(".wasm")) return "application/wasm";
  if (file.endsWith(".svg")) return "image/svg+xml";
  return "application/octet-stream";
}

const server = http.createServer((req, res) => {
  if (req.url === "/health") {
    res.writeHead(200, { "content-type": "application/json" });
    res.end(JSON.stringify({ ok: true, rooms: rooms.size, uptime: Math.round((Date.now() - started) / 1000) }));
    return;
  }
  let url = req.url.split("?")[0];
  if (url === "/") url = "/index.html";
  const file = path.normalize(path.join(dist, url));
  if (!file.startsWith(dist)) {
    res.writeHead(403); res.end(); return;
  }
  fs.readFile(file, (err, data) => {
    if (err) {
      fs.readFile(path.join(dist, "index.html"), (e2, html) => {
        if (e2) { res.writeHead(404); res.end("not found"); return; }
        res.writeHead(200, { "content-type": "text/html" });
        res.end(html);
      });
      return;
    }
    res.writeHead(200, { "content-type": mime(file) });
    res.end(data);
  });
});

const wss = new WebSocketServer({ server });

wss.on("connection", (ws) => {
  ws.room = null;
  ws.slot = -1;
  ws.token = Math.random().toString(36).slice(2);
  ws.on("message", (raw, isBinary) => {
    if (isBinary) return;
    let msg;
    try { msg = JSON.parse(String(raw)); } catch { return; }
    handle(ws, msg);
  });
  ws.on("close", () => {
    const room = rooms.get(ws.room);
    if (!room) return;
    const slot = room.slots[ws.slot];
    if (!slot || slot.ws !== ws) return;
    slot.ws = null;
    slot.droppedAt = Date.now();
    if (!room.started) {
      slot.kind = "open";
      slot.name = "";
      if (room.host === ws.slot) {
        const next = room.slots.findIndex((s) => s.kind === "human" && s.ws);
        room.host = next;
        if (next < 0) { clearRoom(room); return; }
      }
    } else if (!room.slots.some((s) => s.kind === "human" && s.ws)) {
      room.emptySince = Date.now();
    }
    broadcast(room, roomView(room));
  });
});

function clearRoom(room) {
  if (room.timer) clearInterval(room.timer);
  room.worker?.terminate();
  rooms.delete(room.code);
}

function handle(ws, msg) {
  if (msg.type === "create") {
    const map = MAPS[msg.map] ? msg.map : "ridge";
    const n = MAPS[map];
    const room = {
      code: code(),
      map,
      speed: Number(msg.speed ?? 6),
      host: 0,
      started: false,
      slots: Array.from({ length: n }, (_, i) => ({
        kind: i === 0 ? "human" : "open",
        race: 0,
        team: i,
        difficulty: 1,
        name: i === 0 ? String(msg.name || "Player") : "",
        ws: i === 0 ? ws : null,
        token: i === 0 ? ws.token : "",
        droppedAt: 0,
      })),
      game: null,
      timer: null,
      chat: [],
    };
    rooms.set(room.code, room);
    ws.room = room.code;
    ws.slot = 0;
    send(ws, { type: "joined", code: room.code, slot: 0, token: ws.token });
    broadcast(room, roomView(room));
    return;
  }
  if (msg.type === "join") {
    const room = rooms.get(String(msg.code || "").toUpperCase());
    if (!room) { send(ws, { type: "error", text: "No room with that code." }); return; }
    if (msg.token) {
      const idx = room.slots.findIndex((s) => s.token === msg.token);
      if (idx >= 0) {
        room.slots[idx].ws = ws;
        room.slots[idx].droppedAt = 0;
        room.emptySince = 0;
        ws.room = room.code;
        ws.slot = idx;
        send(ws, { type: "joined", code: room.code, slot: idx, token: msg.token, started: room.started });
        broadcast(room, roomView(room));
        return;
      }
    }
    if (room.started) { send(ws, { type: "error", text: "That game has already started." }); return; }
    const idx = room.slots.findIndex((s) => s.kind === "open");
    if (idx < 0) { send(ws, { type: "error", text: "Room is full." }); return; }
    room.slots[idx] = { kind: "human", race: 0, team: idx, difficulty: 1, name: String(msg.name || "Player"), ws, token: ws.token, droppedAt: 0 };
    ws.room = room.code;
    ws.slot = idx;
    send(ws, { type: "joined", code: room.code, slot: idx, token: ws.token });
    broadcast(room, roomView(room));
    return;
  }
  const room = rooms.get(ws.room);
  if (!room) return;
  if (msg.type === "slot" && ws.slot === room.host && !room.started) {
    const s = room.slots[msg.i];
    if (!s) return;
    if (msg.kind === "computer" || msg.kind === "closed" || msg.kind === "open") {
      if (s.kind === "human" && s.ws) return;
      s.kind = msg.kind;
      s.name = msg.kind === "computer" ? "Computer" : "";
      s.ws = null;
    }
    if (typeof msg.race === "number") s.race = msg.race;
    if (typeof msg.team === "number") s.team = msg.team;
    if (typeof msg.difficulty === "number") s.difficulty = msg.difficulty;
    broadcast(room, roomView(room));
    return;
  }
  if (msg.type === "race" && !room.started) {
    room.slots[ws.slot].race = Number(msg.race) || 0;
    broadcast(room, roomView(room));
    return;
  }
  if (msg.type === "map" && ws.slot === room.host && !room.started) {
    if (!MAPS[msg.map]) return;
    const n = MAPS[msg.map];
    room.map = msg.map;
    while (room.slots.length < n) room.slots.push({ kind: "open", race: 0, team: room.slots.length, difficulty: 1, name: "", ws: null, token: "", droppedAt: 0 });
    room.slots.length = n;
    broadcast(room, roomView(room));
    return;
  }
  if (msg.type === "start" && ws.slot === room.host && !room.started) {
    const occupied = room.slots.filter((s) => s.kind === "human" || s.kind === "computer");
    if (occupied.length < 2) { send(ws, { type: "error", text: "Need at least two players." }); return; }
    const slots = room.slots.filter((s) => s.kind === "human" || s.kind === "computer").map((s) => ({
      race: s.race === 3 ? Math.floor(Math.random() * 3) : s.race,
      team: s.team,
      computer: s.kind === "computer",
      difficulty: s.difficulty,
      name: s.name || "Player",
    }));
    // Keep slot index aligned with occupied order for command ownership.
    room.playSlots = room.slots.map((s, i) => ({ ...s, index: i })).filter((s) => s.kind === "human" || s.kind === "computer");
    const seed = (Date.now() ^ (Math.random() * 1e9)) >>> 0;
    room.started = true;
    room.seed = seed;
    room.busy = false;
    room.worker = new Worker(new URL("./worker.js", import.meta.url));
    room.worker.on("message", (m) => {
      if (m.type !== "snaps") return;
      room.busy = false;
      for (let i = 0; i < room.playSlots.length; i++) {
        const slot = room.playSlots[i];
        if (slot.ws && slot.ws.readyState === 1) {
          const snap = m.snaps[i];
          if (process.env.K1DBG) console.log("snap", i, snap?.constructor?.name, snap?.byteLength ?? snap?.length);
          slot.ws.send(snap);
        }
      }
    });
    room.worker.postMessage({ type: "start", map: room.map, seed, slots });
    const ms = [167, 111, 83, 67, 56, 48, 42][Math.max(0, Math.min(6, room.speed))] || 42;
    room.timer = setInterval(() => tick(room), ms);
    broadcast(room, { type: "started", map: room.map, slots, seed, you: null });
    for (const s of room.playSlots) send(s.ws, { type: "you", slot: room.playSlots.indexOf(s), token: s.token });
    return;
  }
  if (msg.type === "cmd" && room.started) {
    const play = room.playSlots.findIndex((s) => s.ws === ws || (s.token && s.token === ws.token));
    if (play < 0) return;
    room.worker?.postMessage({ type: "cmd", player: play, cmd: msg.cmd });
    return;
  }
  if (msg.type === "chat") {
    const text = String(msg.text || "").slice(0, 180);
    broadcast(room, { type: "chat", from: room.slots[ws.slot]?.name || "Player", text });
  }
}

function tick(room) {
  if (room.started && room.emptySince && Date.now() - room.emptySince > 60000) { clearRoom(room); return; }
  if (!room.started || room.busy || !room.worker) return;
  room.busy = true;
  room.worker.postMessage({ type: "tick", players: room.playSlots.length });
}

server.listen(port, "0.0.0.0", () => {
  console.log(`K1 StarCraft listening on http://0.0.0.0:${port}`);
});
