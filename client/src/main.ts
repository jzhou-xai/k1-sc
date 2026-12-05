import { parseSnap, type Snap, type UnitView } from "./parse";
import { sfx, startMusic, unlockAudio, setMuted } from "./audio";
import { GlView, quad, hex } from "./gl";

type Wasm = {
  default: () => Promise<void>;
  start_game: (map: string, seed: number, slots: string) => void;
  command: (player: number, json: string) => void;
  step: () => void;
  snapshot_for: (player: number) => Uint8Array;
  catalog: () => string;
};

const MAPS = [
  { id: "ridge", name: "Ridge Crossing", players: 2 },
  { id: "basins", name: "Twin Basins", players: 2 },
  { id: "triad", name: "Triad", players: 3 },
  { id: "crossroads", name: "Crossroads", players: 4 },
  { id: "ashring", name: "Ash Ring", players: 8 },
];
const RACES = ["Terran", "Protoss", "Zerg", "Random"];
const COLORS = ["#4ea1ff", "#ff5a4a", "#5dce6a", "#e0c14a", "#c77dff", "#ff9f43", "#4ad6c5", "#f2f2f2"];

const app = document.getElementById("app")!;
let wasm: Wasm | null = null;
let catalog: { id: number; name: string; building: boolean; worker: boolean; race: number; tw: number; th: number }[] = [];

let mode: "menu" | "local" | "net" = "menu";
let snap: Snap | null = null;
let prev: Snap | null = null;
let selected = new Set<number>();
let cam = { x: 0, y: 0 };
let keys = new Set<string>();
let groups: number[][] = Array.from({ length: 10 }, () => []);
let pending: string | null = null;
let buildKind: number | null = null;
let buildPage: "basic" | "adv" | null = null;
let roomCode = "";
let roomToken = "";
let ws: WebSocket | null = null;
let mySlot = 0;
let room: any = null;
let acc = 0;
let last = 0;
let mouse = { x: 0, y: 0, down: false, sx: 0, sy: 0 };
let alertAt: { x: number; y: number } | null = null;
const messages: string[] = [];
let glView: GlView | null = null;

async function loadWasm() {
  if (wasm) return;
  const load = new Function("u", "return import(u)") as (u: string) => Promise<Wasm & { default: () => Promise<void> }>;
  const mod = await load("/wasm/k1_sim_wasm.js");
  await mod.default();
  wasm = mod;
  catalog = JSON.parse(mod.catalog()).kinds;
}

function kind(id: number) {
  return catalog.find((k) => k.id === id);
}

function menu() {
  mode = "menu";
  document.getElementById("game")?.remove();
  app.innerHTML = `
    <div class="menu">
      <h1>K1 StarCraft</h1>
      <div class="sub">A browser remake of Brood War melee. Original rules, original art and sound.</div>
      <div class="panel">
        <div class="row"><label>Name <input id="name" value="${localStorage.getItem("k1name") || "Player"}" /></label></div>
        <div class="row">
          <label>Map <select id="map">${MAPS.map((m) => `<option value="${m.id}">${m.name} (${m.players})</option>`).join("")}</select></label>
          <label>Race <select id="race">${RACES.map((r, i) => `<option value="${i}">${r}</option>`).join("")}</select></label>
          <label>Computer <select id="diff"><option value="0">Easy</option><option value="1" selected>Normal</option><option value="2">Hard</option></select></label>
        </div>
        <div class="row">
          <button id="solo">Single player</button>
          <button id="host">Create room</button>
          <input id="code" placeholder="Room code" maxlength="4" />
          <button id="join">Join</button>
          <button id="mute">Mute</button>
        </div>
        <div id="lobby"></div>
        <p class="sub">Controls follow Brood War: right-click orders, A attack, M move, S stop, H hold, P patrol, B build, 0-9 groups, arrows and screen edge move the camera. F1 cycles idle workers.</p>
      </div>
    </div>`;
  const name = () => (document.getElementById("name") as HTMLInputElement).value || "Player";
  document.getElementById("solo")!.onclick = () => startLocal();
  document.getElementById("mute")!.onclick = () => { setMuted(true); };
  document.getElementById("host")!.onclick = () => connect(() => ws!.send(JSON.stringify({ type: "create", name: name(), map: (document.getElementById("map") as HTMLSelectElement).value })));
  document.getElementById("join")!.onclick = () => connect(() => ws!.send(JSON.stringify({ type: "join", name: name(), code: (document.getElementById("code") as HTMLInputElement).value })));
}

function connect(after: () => void) {
  localStorage.setItem("k1name", (document.getElementById("name") as HTMLInputElement).value);
  const proto = location.protocol === "https:" ? "wss" : "ws";
  ws = new WebSocket(`${proto}://${location.host}`);
  ws.binaryType = "arraybuffer";
  ws.onopen = after;
  ws.onclose = () => {
    if (mode !== "net" || !roomToken) return;
    pushMsg("Disconnected. Reconnecting.");
    setTimeout(() => connect(() => ws!.send(JSON.stringify({ type: "join", code: roomCode, token: roomToken }))), 1000);
  };
  ws.onmessage = (ev) => {
    if (typeof ev.data !== "string") {
      prev = snap;
      snap = parseSnap(ev.data);
      onEvents(snap);
      return;
    }
    const msg = JSON.parse(ev.data);
    if (msg.type === "error") alert(msg.text);
    if (msg.type === "joined") {
      mySlot = msg.slot;
      roomCode = msg.code;
      roomToken = msg.token;
      sessionStorage.setItem("k1room", JSON.stringify({ code: roomCode, token: roomToken }));
      if (msg.started && mode !== "net") beginNet();
    }
    if (msg.type === "you") mySlot = msg.slot;
    if (msg.type === "room") { room = msg; drawLobby(); }
    if (msg.type === "started") beginNet();
    if (msg.type === "chat") pushMsg(`${msg.from}: ${msg.text}`);
  };
}

function drawLobby() {
  const el = document.getElementById("lobby");
  if (!el || !room) return;
  el.innerHTML = `<h3>Room ${room.code}</h3>` + room.slots.map((s: any) => `
    <div class="row">
      <span>${s.i + 1}. ${s.kind} ${s.name || ""}</span>
      <select data-race="${s.i}">${RACES.map((r, i) => `<option value="${i}" ${s.race === i ? "selected" : ""}>${r}</option>`).join("")}</select>
      ${room.host === mySlot ? `<button data-cpu="${s.i}">Computer</button><button data-open="${s.i}">Open</button>` : ""}
    </div>`).join("") + (room.host === mySlot ? `<button id="go">Start</button>` : `<div class="sub">Waiting for the host.</div>`);
  el.querySelectorAll("select").forEach((sel) => {
    sel.onchange = () => ws?.send(JSON.stringify({ type: "race", race: Number((sel as HTMLSelectElement).value) }));
  });
  el.querySelectorAll("[data-cpu]").forEach((b) => (b as HTMLButtonElement).onclick = () => ws?.send(JSON.stringify({ type: "slot", i: Number((b as HTMLElement).dataset.cpu), kind: "computer", difficulty: 1 })));
  el.querySelectorAll("[data-open]").forEach((b) => (b as HTMLButtonElement).onclick = () => ws?.send(JSON.stringify({ type: "slot", i: Number((b as HTMLElement).dataset.open), kind: "open" })));
  const go = document.getElementById("go");
  if (go) go.onclick = () => ws?.send(JSON.stringify({ type: "start" }));
}

async function startLocal() {
  unlockAudio();
  await loadWasm();
  const map = (document.getElementById("map") as HTMLSelectElement).value;
  const race = Number((document.getElementById("race") as HTMLSelectElement).value);
  const diff = Number((document.getElementById("diff") as HTMLSelectElement).value);
  const info = MAPS.find((m) => m.id === map)!;
  const slots = [];
  const mine = race === 3 ? Math.floor(Math.random() * 3) : race;
  slots.push({ race: mine, team: 0, computer: false, difficulty: diff, name: "You" });
  for (let i = 1; i < info.players; i++) {
    slots.push({ race: i % 3, team: i, computer: true, difficulty: diff, name: "Computer" });
  }
  wasm!.start_game(map, (Math.random() * 1e9) >>> 0, JSON.stringify(slots));
  mySlot = 0;
  mode = "local";
  showGame();
  startMusic(true);
  last = performance.now();
  requestAnimationFrame(loop);
}

function beginNet() {
  mode = "net";
  showGame();
  startMusic(true);
  last = performance.now();
  requestAnimationFrame(loop);
}

function showGame() {
  app.innerHTML = "";
  const g = document.createElement("div");
  g.id = "game";
  g.style.display = "block";
  g.innerHTML = `<canvas id="view"></canvas><div id="topbar"></div><div id="msgs"></div><div id="banner"></div>
    <div id="hud"><canvas id="minimap" width="164" height="148"></canvas><div id="sel"></div><div id="card"></div></div>`;
  app.appendChild(g);
  const canvas = document.getElementById("view") as HTMLCanvasElement;
  canvas.width = innerWidth;
  canvas.height = innerHeight;
  try { glView = new GlView(canvas); } catch { glView = null; }
  canvas.oncontextmenu = (e) => e.preventDefault();
  canvas.onmousedown = onDown;
  canvas.onmouseup = onUp;
  canvas.onmousemove = (e) => { mouse.x = e.clientX; mouse.y = e.clientY; };
  canvas.onwheel = (e) => { cam.y += e.deltaY; };
  window.onkeydown = onKey;
  window.onkeyup = (e) => keys.delete(e.key);
  window.onresize = () => { canvas.width = innerWidth; canvas.height = innerHeight; };
}

function sendCmd(cmd: object) {
  if (mode === "local") wasm?.command(mySlot, JSON.stringify(cmd));
  else ws?.send(JSON.stringify({ type: "cmd", cmd }));
}

function worldFromScreen(sx: number, sy: number) {
  return { x: cam.x + sx, y: cam.y + sy };
}

function unitAt(x: number, y: number): UnitView | undefined {
  if (!snap) return;
  let best: UnitView | undefined;
  let bestD = 18;
  for (const u of snap.units) {
    const d = Math.hypot(u.x - x, u.y - y);
    const k = kind(u.kind);
    const rad = k?.building ? 28 : 12;
    if (d < rad && d < bestD + (k?.building ? 16 : 0)) { best = u; bestD = d; }
  }
  return best;
}

function onDown(e: MouseEvent) {
  unlockAudio();
  const w = worldFromScreen(e.clientX, e.clientY);
  if (e.button === 0) {
    if (buildKind !== null) {
      const worker = [...selected][0];
      if (worker) sendCmd({ op: "build", worker, kind: buildKind, tx: Math.floor(w.x / 32), ty: Math.floor(w.y / 32) });
      buildKind = null;
      return;
    }
    if (pending) {
      issuePoint(pending, w.x, w.y);
      pending = null;
      return;
    }
    mouse.down = true; mouse.sx = e.clientX; mouse.sy = e.clientY;
  }
  if (e.button === 2) {
    const hit = unitAt(w.x, w.y);
    const ids = [...selected];
    if (!ids.length) return;
    if (hit && hit.owner !== mySlot && hit.owner !== 255) sendCmd({ op: "attack", ids, target: hit.id });
    else if (hit && (kind(hit.kind)?.name === "Minerals" || kind(hit.kind)?.name === "Vespene Geyser" || ["Refinery", "Assimilator", "Extractor"].includes(kind(hit.kind)?.name || ""))) {
      sendCmd({ op: "gather", ids, target: hit.id });
    } else if (hit && hit.owner === mySlot && kind(hit.kind)?.building) {
      sendCmd({ op: "rally", building: hit.id, x: w.x, y: w.y });
    } else sendCmd({ op: "move", ids, x: Math.round(w.x), y: Math.round(w.y), q: e.shiftKey });
    sfx("click");
  }
}

function onUp(e: MouseEvent) {
  if (e.button !== 0 || !mouse.down || !snap) return;
  mouse.down = false;
  const a = worldFromScreen(Math.min(mouse.sx, e.clientX), Math.min(mouse.sy, e.clientY));
  const b = worldFromScreen(Math.max(mouse.sx, e.clientX), Math.max(mouse.sy, e.clientY));
  const drag = Math.hypot(e.clientX - mouse.sx, e.clientY - mouse.sy) > 6;
  const hits = snap.units.filter((u) => u.owner === mySlot && u.x >= a.x && u.x <= b.x && u.y >= a.y && u.y <= b.y);
  if (!e.shiftKey) selected.clear();
  if (drag) hits.forEach((u) => selected.add(u.id));
  else {
    const w = worldFromScreen(e.clientX, e.clientY);
    const hit = unitAt(w.x, w.y);
    if (hit && hit.owner === mySlot) {
      if (e.ctrlKey || e.detail === 2) {
        snap.units.filter((u) => u.owner === mySlot && u.kind === hit.kind).forEach((u) => selected.add(u.id));
      } else selected.add(hit.id);
    }
  }
  sfx("click");
  drawCard();
}

function issuePoint(op: string, x: number, y: number) {
  const ids = [...selected];
  if (op === "move") sendCmd({ op: "move", ids, x: Math.round(x), y: Math.round(y) });
  if (op === "amove") sendCmd({ op: "amove", ids, x: Math.round(x), y: Math.round(y) });
  if (op === "patrol") sendCmd({ op: "patrol", ids, x: Math.round(x), y: Math.round(y) });
  if (op === "ability") sendCmd({ op: "ability", ids, name: pendingAbility, target: 0, x: Math.round(x), y: Math.round(y) });
}
let pendingAbility = "";

function onKey(e: KeyboardEvent) {
  keys.add(e.key);
  if (e.key === "Escape") { pending = null; buildKind = null; buildPage = null; pendingAbility = ""; }
  const ids = [...selected];
  const k = e.key.toLowerCase();
  const first = snap?.units.find((u) => selected.has(u.id));
  const info = first ? kind(first.kind) : undefined;
  if (info?.worker && (k === "b" || k === "v")) { buildPage = k === "b" ? "basic" : "adv"; drawCard(); return; }
  if (buildPage && info?.worker) {
    const choice = buildChoice(snap?.race ?? 0, buildPage, k);
    if (choice !== undefined) { buildKind = choice; buildPage = null; return; }
  }
  if (info?.building) {
    const train = trainKey(info.name, k);
    if (train !== undefined) { sendCmd({ op: "train", building: first!.id, kind: train }); return; }
  }
  if (info && !info.building && !info.worker) {
    const ability = abilityKey(info.name, k);
    if (ability) {
      if (["stim", "siege", "cloak", "burrow", "mine"].includes(ability)) sendCmd({ op: "ability", ids, name: ability, target: 0, x: 0, y: 0 });
      else { pending = "ability"; pendingAbility = ability; }
      return;
    }
  }
  if (k === "a") pending = "amove";
  if (k === "m" && !info?.worker) pending = "move";
  if (k === "p") pending = "patrol";
  if (k === "s" && !info?.worker) sendCmd({ op: "stop", ids });
  if (k === "h") sendCmd({ op: "hold", ids });
  if (k === "g") {
    const mineral = snap?.units.find((u) => kind(u.kind)?.name === "Minerals");
    if (mineral) sendCmd({ op: "gather", ids, target: mineral.id });
  }
  if (e.key === "F1") {
    e.preventDefault();
    const idle = snap?.units.find((u) => u.owner === mySlot && kind(u.kind)?.worker);
    if (idle) { selected = new Set([idle.id]); cam.x = idle.x - innerWidth / 2; cam.y = idle.y - innerHeight / 2; }
  }
  if (/^[0-9]$/.test(e.key)) {
    const n = Number(e.key);
    if (e.ctrlKey) groups[n] = ids;
    else if (groups[n].length) {
      selected = new Set(groups[n]);
      if (e.altKey) {
        const u = snap?.units.find((x) => x.id === groups[n][0]);
        if (u) { cam.x = u.x - innerWidth / 2; cam.y = u.y - innerHeight / 2; }
      }
    }
    drawCard();
  }
  if (e.key === " ") {
    e.preventDefault();
    if (alertAt) { cam.x = alertAt.x - innerWidth / 2; cam.y = alertAt.y - innerHeight / 2; }
  }
  if (e.key === "Enter") {
    const text = prompt("Chat");
    if (text && mode === "net") ws?.send(JSON.stringify({ type: "chat", text }));
  }
  drawCard();
}

function drawCard() {
  const card = document.getElementById("card");
  const sel = document.getElementById("sel");
  if (!card || !sel || !snap) return;
  const units = snap.units.filter((u) => selected.has(u.id));
  sel.textContent = units.length ? units.slice(0, 12).map((u) => `${kind(u.kind)?.name || "?"} ${u.hp}/${u.maxHp}`).join(" · ") : "No selection";
  const first = units[0];
  const buttons: [string, () => void][] = [];
  if (first && kind(first.kind)?.worker) {
    const race = snap.race;
    const basic = race === 0
      ? [["Command Center", "Command Center"], ["Supply Depot", "Supply Depot"], ["Refinery", "Refinery"], ["Barracks", "Barracks"]]
      : race === 1
        ? [["Nexus", "Nexus"], ["Pylon", "Pylon"], ["Assimilator", "Assimilator"], ["Gateway", "Gateway"], ["Forge", "Forge"]]
        : [["Hatchery", "Hatchery"], ["Spawning Pool", "Spawning Pool"], ["Extractor", "Extractor"], ["Creep Colony", "Creep Colony"]];
    for (const [label, name] of basic) {
      const id = catalog.find((c) => c.name === name)?.id;
      if (id !== undefined) buttons.push([label, () => { buildKind = id; }]);
    }
  } else if (first && kind(first.kind)?.building) {
    const trains = trainables(kind(first.kind)!.name);
    for (const name of trains) {
      const id = catalog.find((c) => c.name === name)?.id;
      if (id !== undefined) buttons.push([name, () => sendCmd({ op: "train", building: first.id, kind: id })]);
    }
    buttons.push(["Cancel", () => sendCmd({ op: "cancel", building: first.id })]);
  } else if (first) {
    buttons.push(["Attack", () => { pending = "amove"; }]);
    buttons.push(["Move", () => { pending = "move"; }]);
    buttons.push(["Stop", () => sendCmd({ op: "stop", ids: [...selected] })]);
    buttons.push(["Hold", () => sendCmd({ op: "hold", ids: [...selected] })]);
    const ab = abilityFor(kind(first.kind)?.name || "");
    if (ab) buttons.push([ab, () => { pending = "ability"; pendingAbility = ab; }]);
    if (kind(first.kind)?.name === "Siege Tank") buttons.push(["Siege", () => sendCmd({ op: "ability", ids: [...selected], name: "siege", target: 0, x: 0, y: 0 })]);
  }
  card.innerHTML = "";
  for (const [label, fn] of buttons.slice(0, 9)) {
    const b = document.createElement("button");
    b.textContent = label;
    b.onclick = fn;
    card.appendChild(b);
  }
}

function trainables(building: string): string[] {
  const map: Record<string, string[]> = {
    "Command Center": ["SCV"],
    Barracks: ["Marine", "Firebat", "Medic", "Ghost"],
    Factory: ["Vulture", "Siege Tank", "Goliath"],
    Starport: ["Wraith", "Dropship", "Science Vessel", "Battlecruiser", "Valkyrie"],
    Nexus: ["Probe"],
    Gateway: ["Zealot", "Dragoon", "High Templar", "Dark Templar"],
    "Robotics Facility": ["Shuttle", "Reaver", "Observer"],
    Stargate: ["Scout", "Carrier", "Arbiter", "Corsair"],
    Hatchery: ["Drone", "Zergling", "Overlord", "Hydralisk", "Mutalisk"],
    Lair: ["Drone", "Zergling", "Overlord", "Hydralisk", "Mutalisk", "Queen"],
    Hive: ["Drone", "Zergling", "Overlord", "Hydralisk", "Mutalisk", "Queen", "Ultralisk", "Defiler"],
  };
  return map[building] || [];
}

function kindId(name: string) {
  return catalog.find((c) => c.name === name)?.id;
}

function buildChoice(race: number, page: "basic" | "adv", key: string): number | undefined {
  const table: Record<string, string> = race === 0
    ? (page === "basic"
      ? { c: "Command Center", s: "Supply Depot", r: "Refinery", b: "Barracks", e: "Engineering Bay", t: "Missile Turret", u: "Bunker", a: "Academy" }
      : { f: "Factory", s: "Starport", a: "Armory", i: "Science Facility" })
    : race === 1
      ? (page === "basic"
        ? { n: "Nexus", p: "Pylon", a: "Assimilator", g: "Gateway", f: "Forge", c: "Photon Cannon", y: "Cybernetics Core", b: "Shield Battery" }
        : { r: "Robotics Facility", s: "Stargate", c: "Citadel of Adun", t: "Templar Archives", o: "Observatory" })
      : { h: "Hatchery", s: "Spawning Pool", e: "Extractor", v: "Evolution Chamber", d: "Hydralisk Den", c: "Creep Colony" };
  const name = table[key];
  return name ? kindId(name) : undefined;
}

function trainKey(building: string, key: string): number | undefined {
  const table: Record<string, Record<string, string>> = {
    "Command Center": { s: "SCV" },
    Barracks: { m: "Marine", f: "Firebat", c: "Medic", g: "Ghost" },
    Factory: { v: "Vulture", t: "Siege Tank", g: "Goliath" },
    Starport: { w: "Wraith", d: "Dropship", v: "Science Vessel", b: "Battlecruiser", y: "Valkyrie" },
    Nexus: { p: "Probe" },
    Gateway: { z: "Zealot", d: "Dragoon", t: "High Templar", k: "Dark Templar" },
    "Robotics Facility": { s: "Shuttle", v: "Reaver", o: "Observer" },
    Stargate: { s: "Scout", c: "Carrier", a: "Arbiter", o: "Corsair" },
    Hatchery: { d: "Drone", z: "Zergling", o: "Overlord", h: "Hydralisk", m: "Mutalisk", s: "Scourge" },
    Lair: { d: "Drone", z: "Zergling", o: "Overlord", h: "Hydralisk", m: "Mutalisk", q: "Queen" },
    Hive: { d: "Drone", z: "Zergling", o: "Overlord", h: "Hydralisk", u: "Ultralisk", f: "Defiler" },
  };
  const name = table[building]?.[key];
  return name ? kindId(name) : undefined;
}

function abilityKey(name: string, key: string): string | null {
  const table: Record<string, Record<string, string>> = {
    Marine: { t: "stim" },
    Firebat: { t: "stim" },
    Ghost: { c: "cloak", l: "lockdown" },
    Wraith: { c: "cloak" },
    "Siege Tank": { o: "siege" },
    Vulture: { i: "mine" },
    "Science Vessel": { i: "irradiate", e: "emp" },
    Battlecruiser: { y: "yamato" },
    "High Templar": { t: "storm" },
    "Dark Archon": { e: "maelstrom", f: "feedback", c: "mindcontrol" },
    Arbiter: { t: "stasis", r: "recall" },
    Corsair: { d: "disruption" },
    Queen: { e: "ensnare", b: "broodling" },
    Defiler: { g: "plague", w: "swarm", c: "consume" },
    Zergling: { u: "burrow" },
    Hydralisk: { u: "burrow" },
    Drone: { u: "burrow" },
    Medic: { a: "heal" },
  };
  return table[name]?.[key] || null;
}

function abilityFor(name: string): string | null {
  const map: Record<string, string> = {
    Marine: "stim", Firebat: "stim", Ghost: "cloak", Wraith: "cloak",
    "High Templar": "storm", "Science Vessel": "irradiate", Defiler: "plague",
    Queen: "ensnare", Medic: "heal", Vulture: "mine", Zergling: "burrow",
    Hydralisk: "burrow", Arbiter: "stasis", "Dark Archon": "maelstrom",
    Battlecruiser: "yamato", Comsat: "scan",
  };
  return map[name] || null;
}

function onEvents(s: Snap) {
  for (const e of s.events) {
    pushMsg(e.text);
    if (e.kind === 2) { alertAt = { x: e.x, y: e.y }; sfx("alert"); }
    if (e.kind === 1) sfx("ready");
  }
  if (s.over) {
    const banner = document.getElementById("banner");
    if (banner) {
      banner.style.display = "block";
      banner.textContent = s.winner === mySlot ? "Victory" : "Defeat";
    }
  }
}

function pushMsg(t: string) {
  messages.push(t);
  if (messages.length > 6) messages.shift();
  const el = document.getElementById("msgs");
  if (el) el.innerHTML = messages.map((m) => `<div>${m}</div>`).join("");
}

function loop(now: number) {
  if (mode === "menu") return;
  const dt = now - last;
  last = now;
  if (mode === "local" && wasm) {
    acc += dt;
    while (acc >= 42) {
      wasm.step();
      acc -= 42;
      prev = snap;
      const bytes = wasm.snapshot_for(mySlot);
      snap = parseSnap(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
      onEvents(snap);
    }
  }
  moveCam();
  draw();
  requestAnimationFrame(loop);
}

function moveCam() {
  const sp = 18;
  if (keys.has("ArrowLeft") || mouse.x < 8) cam.x -= sp;
  if (keys.has("ArrowRight") || mouse.x > innerWidth - 8) cam.x += sp;
  if (keys.has("ArrowUp") || mouse.y < 8) cam.y -= sp;
  if (keys.has("ArrowDown") || mouse.y > innerHeight - 8) cam.y += sp;
  if (!snap) return;
  cam.x = Math.max(0, Math.min(cam.x, snap.mapW * 32 - innerWidth));
  cam.y = Math.max(0, Math.min(cam.y, snap.mapH * 32 - innerHeight + 160));
}

function draw() {
  const canvas = document.getElementById("view") as HTMLCanvasElement | null;
  if (!canvas || !snap) return;
  const w = canvas.width, h = canvas.height;
  if (glView) { drawGl(w, h); return; }
  const ctx = canvas.getContext("2d")!;
  ctx.fillStyle = "#05070a";
  ctx.fillRect(0, 0, w, h);
  const t0x = Math.floor(cam.x / 32), t0y = Math.floor(cam.y / 32);
  const t1x = Math.ceil((cam.x + w) / 32), t1y = Math.ceil((cam.y + h) / 32);
  for (let ty = t0y; ty <= t1y; ty++) {
    for (let tx = t0x; tx <= t1x; tx++) {
      if (tx < 0 || ty < 0 || tx >= snap.mapW || ty >= snap.mapH) continue;
      const fog = snap.fog[ty * snap.mapW + tx];
      const creep = snap.creep[ty * snap.mapW + tx];
      let col = creep ? "#3a2a28" : ((tx + ty) & 1) ? "#1c2830" : "#18242c";
      if (fog === 0) col = "#05070a";
      else if (fog === 1) col = creep ? "#241c1b" : "#10161c";
      ctx.fillStyle = col;
      ctx.fillRect(tx * 32 - cam.x, ty * 32 - cam.y, 32, 32);
    }
  }
  const alpha = mode === "local" ? Math.min(1, acc / 42) : 1;
  for (const u of snap.units) {
    const fog = fogAt(u.x, u.y);
    if (u.owner !== mySlot && u.owner !== 255 && fog !== 2) continue;
    let x = u.x, y = u.y;
    const old = prev?.units.find((p) => p.id === u.id);
    if (old && mode === "local") { x = old.x + (u.x - old.x) * alpha; y = old.y + (u.y - old.y) * alpha; }
    const sx = x - cam.x, sy = y - cam.y;
    const k = kind(u.kind);
    const color = u.owner === 255 ? (k?.name === "Minerals" ? "#6ec6ff" : "#7ddea0") : COLORS[u.owner % COLORS.length];
    ctx.globalAlpha = (u.flags & 1) || (u.flags & 2) ? 0.45 : 1;
    if (k?.building) {
      ctx.fillStyle = color;
      ctx.fillRect(sx - (k.tw * 16), sy - (k.th * 16), k.tw * 32, k.th * 32);
      if (u.flags & 8) { ctx.strokeStyle = "#fff"; ctx.strokeRect(sx - k.tw * 16, sy - k.th * 16, k.tw * 32 * (u.hp / Math.max(1, u.maxHp)), 4); }
    } else {
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(sx, sy, k?.worker ? 6 : 8, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#081018";
      ctx.fillRect(sx - 2, sy - 2, 4, 4);
    }
    ctx.globalAlpha = 1;
    if (selected.has(u.id)) {
      ctx.strokeStyle = "#d7ffb0";
      ctx.strokeRect(sx - 12, sy - 12, 24, 24);
    }
    if (u.hp < u.maxHp || selected.has(u.id)) {
      ctx.fillStyle = "#1a1a1a";
      ctx.fillRect(sx - 12, sy - 16, 24, 3);
      ctx.fillStyle = u.hp / u.maxHp > 0.5 ? "#6dce5a" : "#e0b040";
      ctx.fillRect(sx - 12, sy - 16, 24 * Math.max(0, u.hp / Math.max(1, u.maxHp)), 3);
    }
  }
  if (mouse.down) {
    ctx.strokeStyle = "#d7ffb0";
    ctx.strokeRect(mouse.sx, mouse.sy, mouse.x - mouse.sx, mouse.y - mouse.sy);
  }
  const top = document.getElementById("topbar");
  if (top) top.textContent = `Minerals ${snap.minerals}   Gas ${snap.gas}   Supply ${Math.floor(snap.supplyUsed / 2)}/${Math.floor(snap.supplyCap / 2)}`;
  drawMinimap();
}

function drawGl(w: number, h: number) {
  if (!glView || !snap) return;
  const verts: number[] = [];
  const t0x = Math.floor(cam.x / 32), t0y = Math.floor(cam.y / 32);
  const t1x = Math.ceil((cam.x + w) / 32), t1y = Math.ceil((cam.y + h) / 32);
  for (let ty = t0y; ty <= t1y; ty++) {
    for (let tx = t0x; tx <= t1x; tx++) {
      if (tx < 0 || ty < 0 || tx >= snap.mapW || ty >= snap.mapH) continue;
      const fog = snap.fog[ty * snap.mapW + tx];
      const creep = snap.creep[ty * snap.mapW + tx];
      let rgb: [number, number, number] = creep ? [0.23, 0.16, 0.16] : ((tx + ty) & 1) ? [0.11, 0.16, 0.19] : [0.09, 0.14, 0.17];
      if (fog === 0) rgb = [0.02, 0.03, 0.04];
      else if (fog === 1) rgb = creep ? [0.14, 0.11, 0.11] : [0.06, 0.09, 0.11];
      quad(verts, tx * 32 - cam.x, ty * 32 - cam.y, 32, 32, rgb[0], rgb[1], rgb[2]);
    }
  }
  for (const u of snap.units) {
    if (u.owner !== mySlot && u.owner !== 255 && fogAt(u.x, u.y) !== 2) continue;
    const k = kind(u.kind);
    const color = u.owner === 255 ? (k?.name === "Minerals" ? "#6ec6ff" : "#7ddea0") : COLORS[u.owner % COLORS.length];
    const [r, g, b] = hex(color);
    const sx = u.x - cam.x, sy = u.y - cam.y;
    if (k?.building) quad(verts, sx - k.tw * 16, sy - k.th * 16, k.tw * 32, k.th * 32, r, g, b, (u.flags & 8) ? 0.7 : 1);
    else quad(verts, sx - 7, sy - 7, 14, 14, r, g, b, ((u.flags & 1) || (u.flags & 2)) ? 0.45 : 1);
    if (selected.has(u.id)) quad(verts, sx - 11, sy - 11, 22, 2, 0.84, 1, 0.69);
  }
  glView.draw(w, h, verts);
  const top = document.getElementById("topbar");
  if (top) top.textContent = `Minerals ${snap.minerals}   Gas ${snap.gas}   Supply ${Math.floor(snap.supplyUsed / 2)}/${Math.floor(snap.supplyCap / 2)}`;
  drawMinimap();
}

function fogAt(x: number, y: number) {
  if (!snap) return 0;
  const tx = Math.floor(x / 32), ty = Math.floor(y / 32);
  if (tx < 0 || ty < 0 || tx >= snap.mapW || ty >= snap.mapH) return 0;
  return snap.fog[ty * snap.mapW + tx];
}

function drawMinimap() {
  const c = document.getElementById("minimap") as HTMLCanvasElement | null;
  if (!c || !snap) return;
  const ctx = c.getContext("2d")!;
  ctx.fillStyle = "#000";
  ctx.fillRect(0, 0, c.width, c.height);
  const sx = c.width / snap.mapW, sy = c.height / snap.mapH;
  for (let y = 0; y < snap.mapH; y++) {
    for (let x = 0; x < snap.mapW; x++) {
      const f = snap.fog[y * snap.mapW + x];
      ctx.fillStyle = f === 0 ? "#000" : f === 1 ? "#1a2420" : "#2c4034";
      ctx.fillRect(x * sx, y * sy, sx + 0.5, sy + 0.5);
    }
  }
  for (const u of snap.units) {
    if (u.owner !== mySlot && fogAt(u.x, u.y) !== 2) continue;
    ctx.fillStyle = u.owner === 255 ? "#8fd3ff" : COLORS[u.owner % COLORS.length];
    ctx.fillRect((u.x / 32) * sx, (u.y / 32) * sy, 2, 2);
  }
  ctx.strokeStyle = "#fff";
  ctx.strokeRect((cam.x / 32) * sx, (cam.y / 32) * sy, (innerWidth / 32) * sx, (innerHeight / 32) * sy);
  c.onclick = (e) => {
    const r = c.getBoundingClientRect();
    cam.x = ((e.clientX - r.left) / c.width) * snap!.mapW * 32 - innerWidth / 2;
    cam.y = ((e.clientY - r.top) / c.height) * snap!.mapH * 32 - innerHeight / 2;
  };
}

menu();
