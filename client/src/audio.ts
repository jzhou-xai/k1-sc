let ctx: AudioContext | null = null;
let music: { stop: () => void } | null = null;
let muted = false;

export function unlockAudio() {
  if (!ctx) ctx = new AudioContext();
  if (ctx.state === "suspended") void ctx.resume();
}

export function setMuted(v: boolean) {
  muted = v;
  if (v) music?.stop();
}

function tone(freq: number, dur: number, type: OscillatorType, gain = 0.04) {
  if (!ctx || muted) return;
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.type = type;
  o.frequency.value = freq;
  g.gain.value = gain;
  g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + dur);
  o.connect(g).connect(ctx.destination);
  o.start();
  o.stop(ctx.currentTime + dur);
}

function noise(dur: number, gain = 0.03) {
  if (!ctx || muted) return;
  const n = Math.floor(ctx.sampleRate * dur);
  const buf = ctx.createBuffer(1, n, ctx.sampleRate);
  const data = buf.getChannelData(0);
  for (let i = 0; i < n; i++) data[i] = (Math.random() * 2 - 1) * (1 - i / n);
  const src = ctx.createBufferSource();
  const g = ctx.createGain();
  src.buffer = buf;
  g.gain.value = gain;
  src.connect(g).connect(ctx.destination);
  src.start();
}

export function sfx(kind: "shot" | "boom" | "click" | "alert" | "ready") {
  unlockAudio();
  if (kind === "shot") tone(420 + Math.random() * 80, 0.06, "square", 0.02);
  if (kind === "boom") { noise(0.18, 0.05); tone(90, 0.2, "sawtooth", 0.03); }
  if (kind === "click") tone(660, 0.04, "triangle", 0.03);
  if (kind === "alert") { tone(520, 0.12, "square", 0.03); tone(390, 0.16, "square", 0.025); }
  if (kind === "ready") tone(740, 0.1, "triangle", 0.03);
}

export function startMusic(match: boolean) {
  unlockAudio();
  if (!ctx || muted) return;
  music?.stop();
  const notes = match ? [110, 130.8, 146.8, 164.8, 146.8, 130.8] : [98, 123.5, 146.8, 123.5];
  let i = 0;
  let stopped = false;
  const tick = () => {
    if (stopped || !ctx) return;
    tone(notes[i % notes.length], 0.45, "sine", 0.015);
    tone(notes[i % notes.length] * 1.5, 0.4, "triangle", 0.008);
    i++;
  };
  const id = window.setInterval(tick, match ? 480 : 640);
  tick();
  music = { stop: () => { stopped = true; clearInterval(id); } };
}
