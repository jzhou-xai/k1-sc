const VS = `
attribute vec2 a_pos;
attribute vec4 a_color;
uniform vec2 u_res;
varying vec4 v_color;
void main() {
  vec2 clip = (a_pos / u_res) * 2.0 - 1.0;
  gl_Position = vec4(clip.x, -clip.y, 0.0, 1.0);
  v_color = a_color;
}`;

const FS = `
precision mediump float;
varying vec4 v_color;
void main() { gl_FragColor = v_color; }`;

export class GlView {
  gl: WebGLRenderingContext;
  prog: WebGLProgram;
  buf: WebGLBuffer;
  posLoc: number;
  colLoc: number;
  resLoc: WebGLUniformLocation;
  data = new Float32Array(0);

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: false }) || canvas.getContext("webgl", { alpha: false, antialias: false });
    if (!gl) throw new Error("no webgl");
    this.gl = gl;
    const vs = this.shader(gl.VERTEX_SHADER, VS);
    const fs = this.shader(gl.FRAGMENT_SHADER, FS);
    const prog = gl.createProgram()!;
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) || "link");
    this.prog = prog;
    this.buf = gl.createBuffer()!;
    this.posLoc = gl.getAttribLocation(prog, "a_pos");
    this.colLoc = gl.getAttribLocation(prog, "a_color");
    this.resLoc = gl.getUniformLocation(prog, "u_res")!;
  }

  shader(type: number, src: string) {
    const gl = this.gl;
    const sh = gl.createShader(type)!;
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh) || "shader");
    return sh;
  }

  draw(width: number, height: number, verts: number[]) {
    const gl = this.gl;
    gl.viewport(0, 0, width, height);
    gl.clearColor(0.02, 0.03, 0.04, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!verts.length) return;
    this.data = new Float32Array(verts);
    gl.useProgram(this.prog);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buf);
    gl.bufferData(gl.ARRAY_BUFFER, this.data, gl.DYNAMIC_DRAW);
    gl.uniform2f(this.resLoc, width, height);
    gl.enableVertexAttribArray(this.posLoc);
    gl.enableVertexAttribArray(this.colLoc);
    gl.vertexAttribPointer(this.posLoc, 2, gl.FLOAT, false, 24, 0);
    gl.vertexAttribPointer(this.colLoc, 4, gl.FLOAT, false, 24, 8);
    gl.drawArrays(gl.TRIANGLES, 0, verts.length / 6);
  }
}

export function quad(out: number[], x: number, y: number, w: number, h: number, r: number, g: number, b: number, a = 1) {
  const x2 = x + w, y2 = y + h;
  out.push(x, y, r, g, b, a, x2, y, r, g, b, a, x, y2, r, g, b, a);
  out.push(x2, y, r, g, b, a, x2, y2, r, g, b, a, x, y2, r, g, b, a);
}

export function hex(color: string): [number, number, number] {
  const n = parseInt(color.slice(1), 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
