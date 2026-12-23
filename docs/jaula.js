// Animación del bolillero. Solo ilustra: el sorteo ya lo decidió Rust.

import { quieto } from "./comun.js";

const LADO = 300, CX = 150, CY = 138, R = 122, r = 10.5;
const COLOR = ["#2463c4", "#d23a2e", "#ffffff", "#1b8a4e", "#f5b81f"];

export class Jaula {
  constructor(lienzo) {
    this.lienzo = lienzo;
    this.ctx = lienzo.getContext("2d");
    const escala = Math.max(2, devicePixelRatio);
    lienzo.width = lienzo.height = LADO * escala;
    this.ctx.scale(escala, escala);
    this.bolas = [];
    this.angulo = 0;
    this.giro = 0;
    document.fonts.ready.then(() => this.dibujar());
  }

  /** Coloca las bolas que quedan, ya asentadas. */
  llenar(salieron) {
    const fuera = new Set(salieron);
    const antes = new Map(this.bolas.map((b) => [b.n, b]));
    this.bolas = [];
    let nuevas = false;
    for (let n = 1; n <= 75; n++) {
      if (fuera.has(n)) continue;
      if (!antes.has(n)) nuevas = true;
      const a = Math.random() * 7, d = Math.sqrt(Math.random()) * (R - r);
      this.bolas.push(antes.get(n) ?? { n, x: CX + d * Math.cos(a), y: CY + d * Math.sin(a), vx: 0, vy: 0 });
    }
    if (nuevas) for (let i = 0; i < 260; i++) this.paso();
    this.dibujar();
  }

  /** Gira durante `ms` y luego deja que las bolas se asienten. */
  girar(ms) {
    if (quieto.matches) return;
    const inicio = performance.now();
    cancelAnimationFrame(this.cuadro);
    const ciclo = (t) => {
      const pasado = t - inicio;
      this.giro = pasado < ms ? 1 : 0;
      if (this.giro) this.angulo += 0.075;
      this.paso(); this.paso();
      this.dibujar();
      if (pasado < ms + 1600) this.cuadro = requestAnimationFrame(ciclo);
    };
    this.cuadro = requestAnimationFrame(ciclo);
  }

  paso() {
    const b = this.bolas;
    for (const p of b) {
      p.vy += 0.16;
      if (this.giro) {
        // El aire empuja hacia arriba por el centro y la jaula arrastra por los bordes.
        const dx = p.x - CX, dy = p.y - CY;
        p.vx += -dy * 0.0012 + (Math.random() - 0.5) * 0.9;
        p.vy += dx * 0.0012 + (Math.random() - 0.5) * 0.9 - (dy > 20 && Math.abs(dx) < 60 ? 0.8 : 0);
      }
      p.vx *= 0.985; p.vy *= 0.985;
      p.x += p.vx; p.y += p.vy;
    }
    // Varias pasadas para que las bolas apiladas no se encimen.
    for (let k = 0; k < 5; k++) { this.separar(); this.contener(); }
  }

  separar() {
    const b = this.bolas;
    for (let i = 0; i < b.length; i++) {
      for (let j = i + 1; j < b.length; j++) {
        const dx = b[j].x - b[i].x, dy = b[j].y - b[i].y, d2 = dx * dx + dy * dy;
        if (d2 >= 4 * r * r || d2 === 0) continue;
        const d = Math.sqrt(d2), nx = dx / d, ny = dy / d, e = (2 * r - d) / 2;
        b[i].x -= nx * e; b[i].y -= ny * e; b[j].x += nx * e; b[j].y += ny * e;
        const v = (b[j].vx - b[i].vx) * nx + (b[j].vy - b[i].vy) * ny;
        if (v < 0) {
          const k = v * 0.6;
          b[i].vx += k * nx; b[i].vy += k * ny; b[j].vx -= k * nx; b[j].vy -= k * ny;
        }
      }
    }
  }

  contener() {
    for (const p of this.bolas) {
      const dx = p.x - CX, dy = p.y - CY, d = Math.hypot(dx, dy);
      if (d <= R - r) continue;
      const nx = dx / d, ny = dy / d, v = p.vx * nx + p.vy * ny;
      p.x = CX + nx * (R - r); p.y = CY + ny * (R - r);
      if (v > 0) { p.vx -= 1.4 * v * nx; p.vy -= 1.4 * v * ny; }
    }
  }

  dibujar() {
    const c = this.ctx, tinta = "#1b2c6b";
    c.clearRect(0, 0, LADO, LADO);
    // Soporte
    c.strokeStyle = tinta; c.lineCap = "round"; c.lineJoin = "round"; c.lineWidth = 7;
    c.beginPath(); c.moveTo(CX - R - 12, CY); c.lineTo(CX - R + 4, 292); c.lineTo(CX + R - 4, 292); c.lineTo(CX + R + 12, CY); c.stroke();
    c.fillStyle = "rgb(255 255 255 / .45)";
    c.beginPath(); c.arc(CX, CY, R, 0, 7); c.fill();
    // Bolas
    c.textAlign = "center"; c.textBaseline = "middle"; c.font = "800 9px Archivo";
    for (const p of this.bolas) {
      const col = Math.floor((p.n - 1) / 15);
      c.fillStyle = COLOR[col];
      c.beginPath(); c.arc(p.x, p.y, r - 0.3, 0, 7); c.fill();
      if (col === 2) { c.strokeStyle = "#4a5a8c"; c.lineWidth = 0.8; c.stroke(); }
      c.fillStyle = "#fff";
      c.beginPath(); c.arc(p.x, p.y, 7, 0, 7); c.fill();
      c.fillStyle = tinta; c.fillText(p.n, p.x, p.y + 0.6);
    }
    // Alambres de la jaula: meridianos que giran sobre el eje horizontal.
    c.strokeStyle = "rgb(27 44 107 / .5)"; c.lineWidth = 1.4;
    for (let i = 0; i < 6; i++) {
      const s = Math.sin(this.angulo + (i * Math.PI) / 6);
      c.beginPath(); c.ellipse(CX, CY, R, Math.abs(s) * R, 0, s > 0 ? 0 : Math.PI, s > 0 ? Math.PI : 2 * Math.PI); c.stroke();
    }
    c.strokeStyle = tinta; c.lineWidth = 5;
    c.beginPath(); c.arc(CX, CY, R + 1, 0, 7); c.stroke();
    c.fillStyle = tinta;
    for (const x of [CX - R - 12, CX + R + 12]) { c.beginPath(); c.arc(x, CY, 8, 0, 7); c.fill(); }
  }
}
