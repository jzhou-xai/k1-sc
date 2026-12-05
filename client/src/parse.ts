export type UnitView = {
  id: number; owner: number; kind: number; x: number; y: number;
  hp: number; shield: number; energy: number; flags: number; facing: number; maxHp: number;
};
export type Snap = {
  frame: number; player: number; minerals: number; gas: number;
  supplyUsed: number; supplyCap: number; mapW: number; mapH: number;
  over: boolean; winner: number; race: number;
  units: UnitView[]; fog: Uint8Array; creep: Uint8Array;
  events: { kind: number; x: number; y: number; text: string }[];
};

export function parseSnap(buf: ArrayBuffer): Snap {
  const v = new DataView(buf);
  let o = 0;
  const u32 = () => { const n = v.getUint32(o, true); o += 4; return n; };
  const u16 = () => { const n = v.getUint16(o, true); o += 2; return n; };
  const i16 = () => { const n = v.getInt16(o, true); o += 2; return n; };
  const i32 = () => { const n = v.getInt32(o, true); o += 4; return n; };
  const u8 = () => v.getUint8(o++);
  const magic = u32();
  if (magic !== 0x314b5343) throw new Error("bad snapshot");
  const frame = u32();
  const player = u8();
  const minerals = i32();
  const gas = i32();
  const supplyUsed = u16();
  const supplyCap = u16();
  const unitCount = u16();
  const eventCount = u16();
  const mapW = u16();
  const mapH = u16();
  const over = u8() === 1;
  const winner = u8();
  const race = u8();
  const units: UnitView[] = [];
  for (let i = 0; i < unitCount; i++) {
    units.push({
      id: u16(), owner: u8(), kind: u8(), x: i16(), y: i16(),
      hp: u16(), shield: u16(), energy: u8(), flags: u8(), facing: u8(), maxHp: u16(),
    });
  }
  const fog = new Uint8Array(buf, o, mapW * mapH); o += mapW * mapH;
  const creep = new Uint8Array(buf, o, mapW * mapH); o += mapW * mapH;
  const events = [];
  for (let i = 0; i < eventCount; i++) {
    const kind = u8();
    const x = i16();
    const y = i16();
    const n = u8();
    const text = new TextDecoder().decode(new Uint8Array(buf, o, n));
    o += n;
    events.push({ kind, x, y, text });
  }
  return { frame, player, minerals, gas, supplyUsed, supplyCap, mapW, mapH, over, winner, race, units, fog, creep, events };
}
