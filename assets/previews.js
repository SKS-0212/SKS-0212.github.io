/* =========================================================
   Live previews drawn on small canvases.
   Three generic animations, one per kind of project:
     game     an arcade rally: two paddles and a ball
     system   a terminal typing commands and printing bytes
     backend  requests travelling through servers and a database
   Previews run only while visible and stop for reduced motion.
   ========================================================= */

(() => {
    "use strict";

    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    function colors() {
        const style = getComputedStyle(document.documentElement);
        const read = (name, fallback) => style.getPropertyValue(name).trim() || fallback;

        return {
            fg: read("--prev-fg", "#ffffff"),
            dim: read("--prev-dim", "#4a4a4a"),
            accent: read("--prev-accent", "#ffffff"),
            mono: read("--font-mono", "ui-monospace, Consolas, monospace"),
        };
    }

    /* ---------- game: an arcade rally ---------- */

    function game(W, H, u) {
        let bx = W / 2, by = H / 2, vx = 2.4 * u, vy = 1.7 * u;
        let ly = H / 2, ry = H / 2;
        const ph = H * 0.24, pw = 6 * u, m = 14 * u, r = 4 * u;

        return {
            step() {
                bx += vx; by += vy;
                if (by < r || by > H - r) vy = -vy;
                if (bx < m + pw + r && vx < 0) vx = -vx;
                if (bx > W - m - pw - r && vx > 0) vx = -vx;
                ly += (by - ly) * 0.09;
                ry += (by - ry) * 0.09;
            },
            draw(x, c) {
                x.fillStyle = c.dim;
                for (let y = 8 * u; y < H; y += 16 * u) x.fillRect(W / 2 - u, y, 2 * u, 8 * u);
                x.fillStyle = c.fg;
                x.fillRect(m, ly - ph / 2, pw, ph);
                x.fillRect(W - m - pw, ry - ph / 2, pw, ph);
                x.fillStyle = c.accent;
                x.fillRect(bx - r, by - r, r * 2, r * 2);
            },
        };
    }

    /* ---------- system: a terminal ---------- */

    function system(W, H, u) {
        const script = [
            "$ cargo build --release",
            "   Compiling hexview v0.1.0",
            "    Finished release in 2.4s",
            "$ ./hexview data.bin",
            "00000000  7f 45 4c 46 02 01 01 00",
            "$ systemctl status api",
            "  Active: active (running)",
            "$ tail -f access.log",
            "GET /health 200 3ms",
        ];
        const size = 12 * u, rowH = 17 * u;
        const maxRows = Math.floor((H - 16 * u) / rowH);
        let lines = [], li = 0, ci = 0, pause = 0, t = 0;

        return {
            step() {
                t += 1;
                if (pause > 0) { pause -= 1; return; }
                const line = script[li];
                if (line.startsWith("$ ")) {
                    if (ci < line.length) {
                        ci += t % 2;
                    } else {
                        lines.push(line);
                        li = (li + 1) % script.length;
                        ci = 0;
                        pause = 22;
                    }
                } else {
                    lines.push(line);
                    li = (li + 1) % script.length;
                    pause = 10;
                }
                if (lines.length > maxRows - 1) lines = lines.slice(lines.length - (maxRows - 1));
            },
            draw(x, c) {
                x.font = size + "px " + c.mono;
                x.textBaseline = "top";

                const typing = script[li].startsWith("$ ") ? script[li].slice(0, ci) : "";
                const all = lines.concat([typing]);

                all.forEach((line, i) => {
                    const y = 10 * u + i * rowH;
                    const command = line.startsWith("$ ");
                    x.fillStyle = command ? c.accent : c.dim;
                    x.fillText(command ? "$" : line, 12 * u, y);
                    if (command) {
                        x.fillStyle = c.fg;
                        x.fillText(line.slice(2), 12 * u + 14 * u, y);
                    }
                });

                if (t % 40 < 20) {
                    const y = 10 * u + (all.length - 1) * rowH;
                    const w = typing.startsWith("$ ") ? 14 * u + x.measureText(typing.slice(2)).width : 0;
                    x.fillStyle = c.accent;
                    x.fillRect(12 * u + w + (typing ? 2 * u : 0), y, 7 * u, size);
                }
            },
        };
    }

    /* ---------- backend: requests through servers ---------- */

    function backend(W, H, u) {
        const nodes = [[0.1, 0.5], [0.34, 0.5], [0.62, 0.24], [0.62, 0.76], [0.9, 0.5]]
            .map(([nx, ny]) => ({ x: nx * W, y: ny * H, pulse: 0 }));
        const edges = [[0, 1], [1, 2], [1, 3], [2, 4], [3, 4]];
        const routes = [[0, 1, 2, 4, 2, 1, 0], [0, 1, 3, 4, 3, 1, 0]];
        let packets = [], t = 0, count = 0;

        return {
            step() {
                t += 1;
                if (t % 46 === 0) {
                    packets.push({ route: routes[count % 2], leg: 0, p: 0 });
                    count += 1;
                }
                packets.forEach((pk) => {
                    pk.p += 0.028;
                    if (pk.p >= 1) {
                        pk.p = 0;
                        pk.leg += 1;
                        const arrived = pk.route[pk.leg];
                        if (arrived !== undefined) nodes[arrived].pulse = 1;
                    }
                });
                packets = packets.filter((pk) => pk.leg < pk.route.length - 1);
                nodes.forEach((n) => { n.pulse = Math.max(0, n.pulse - 0.03); });
            },
            draw(x, c) {
                x.lineWidth = 1.5 * u;
                x.strokeStyle = c.dim;
                edges.forEach(([a, b]) => {
                    x.beginPath();
                    x.moveTo(nodes[a].x, nodes[a].y);
                    x.lineTo(nodes[b].x, nodes[b].y);
                    x.stroke();
                });

                nodes.forEach((n) => {
                    if (n.pulse > 0) {
                        const grow = (1 - n.pulse) * 12 * u;
                        x.strokeStyle = c.accent;
                        x.globalAlpha = n.pulse;
                        x.strokeRect(n.x - 10 * u - grow, n.y - 10 * u - grow, 20 * u + grow * 2, 20 * u + grow * 2);
                        x.globalAlpha = 1;
                    }
                    x.fillStyle = c.fg;
                    x.fillRect(n.x - 6 * u, n.y - 6 * u, 12 * u, 12 * u);
                });

                x.fillStyle = c.accent;
                packets.forEach((pk) => {
                    const a = nodes[pk.route[pk.leg]];
                    const b = nodes[pk.route[pk.leg + 1]];
                    if (!a || !b) return;
                    x.fillRect(a.x + (b.x - a.x) * pk.p - 3 * u, a.y + (b.y - a.y) * pk.p - 3 * u, 6 * u, 6 * u);
                });
            },
        };
    }

    const kinds = { game, system, backend };

    /* ---------- runner ---------- */

    function create(canvas, kind) {
        const ctx = canvas.getContext("2d");
        const W = canvas.width;
        const H = canvas.height;
        const u = W / 320;

        let sim = (kinds[kind] || game)(W, H, u);
        let running = false;
        let frame = 0;

        function paint() {
            ctx.clearRect(0, 0, W, H);
            sim.draw(ctx, colors());
        }

        function loop() {
            if (!running) return;
            sim.step();
            paint();
            frame = requestAnimationFrame(loop);
        }

        function start() {
            if (running || reduced) return;
            running = true;
            frame = requestAnimationFrame(loop);
        }

        function stop() {
            running = false;
            cancelAnimationFrame(frame);
        }

        function setKind(next) {
            if (!kinds[next]) return;
            sim = kinds[next](W, H, u);
            for (let i = 0; i < 90; i++) sim.step();
            paint();
        }

        for (let i = 0; i < 120; i++) sim.step();
        paint();

        if ("IntersectionObserver" in window) {
            new IntersectionObserver((entries) => {
                if (entries[0].isIntersecting) start(); else stop();
            }, { threshold: 0.1 }).observe(canvas);
        } else {
            start();
        }

        return { setKind, repaint: paint };
    }

    window.Previews = { create };

    document.querySelectorAll("canvas[data-preview]").forEach((canvas) => {
        canvas.previewApi = create(canvas, canvas.dataset.preview);
    });
})();
