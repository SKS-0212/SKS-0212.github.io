/* =========================================================
   Game archive: menu, scroll reveals, tagline, cursor preview, player
   ========================================================= */

(() => {
    "use strict";

    const reducedMotion = window.matchMedia(
        "(prefers-reduced-motion: reduce)"
    ).matches;

    /* ---------- Theme ---------- */

    const root = document.documentElement;
    const THEME_KEY = "rustfolio-theme";

    function currentTheme() {
        return root.dataset.theme === "light" ? "light" : "dark";
    }

    function updateThemeButtons() {
        const isDark = currentTheme() === "dark";

        document.querySelectorAll("[data-theme-toggle]").forEach((button) => {
            const icon = button.querySelector("i");

            if (icon) {
                icon.className = isDark ? "ph ph-sun" : "ph ph-moon";
            }

            button.setAttribute(
                "aria-label",
                isDark ? "Switch to light mode" : "Switch to dark mode"
            );
        });
    }

    function initializeTheme() {
        updateThemeButtons();

        document.querySelectorAll("[data-theme-toggle]").forEach((button) => {
            button.addEventListener("click", () => {
                const next = currentTheme() === "dark" ? "light" : "dark";

                root.dataset.theme = next;

                try {
                    localStorage.setItem(THEME_KEY, next);
                } catch (_) {
                    // The theme still applies for this visit.
                }

                updateThemeButtons();
            });
        });
    }

    /* ---------- Header: hairline after scrolling, hides while reading down ---------- */

    function initializeHeader() {
        const header = document.querySelector("[data-header]");

        if (!header) {
            return;
        }

        let lastY = window.scrollY;
        let pending = false;

        function update() {
            pending = false;

            const y = window.scrollY;
            const menuOpen = document.body.style.overflow === "hidden";
            const focusInside = header.contains(document.activeElement);

            header.classList.toggle("is-scrolled", y > 16);
            header.classList.toggle(
                "is-hidden",
                y > lastY && y > 240 && !menuOpen && !focusInside
            );

            lastY = y;
        }

        window.addEventListener(
            "scroll",
            () => {
                if (!pending) {
                    pending = true;
                    requestAnimationFrame(update);
                }
            },
            { passive: true }
        );

        update();
    }

    /* ---------- Mobile menu ---------- */

    function initializeMenu() {
        const toggle = document.querySelector("[data-menu-toggle]");
        const panel = document.querySelector("[data-menu-panel]");

        if (!toggle || !panel) {
            return;
        }

        function setOpen(open) {
            toggle.setAttribute("aria-expanded", String(open));
            toggle.setAttribute("aria-label", open ? "Close menu" : "Open menu");
            panel.classList.toggle("is-open", open);
            document.body.style.overflow = open ? "hidden" : "";
        }

        toggle.addEventListener("click", () => {
            setOpen(toggle.getAttribute("aria-expanded") !== "true");
        });

        panel.querySelectorAll("a").forEach((link) => {
            link.addEventListener("click", () => setOpen(false));
        });

        document.addEventListener("keydown", (event) => {
            if (event.key === "Escape") {
                setOpen(false);
            }
        });
    }

    /* ---------- Scroll reveals (once per section) ---------- */

    function initializeReveals() {
        const items = document.querySelectorAll(".reveal");

        if (items.length === 0) {
            return;
        }

        if (reducedMotion || !("IntersectionObserver" in window)) {
            items.forEach((item) => item.classList.add("is-visible"));
            return;
        }

        const observer = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (entry.isIntersecting) {
                        entry.target.classList.add("is-visible");
                        observer.unobserve(entry.target);
                    }
                });
            },
            { rootMargin: "0px 0px -10% 0px", threshold: 0.05 }
        );

        items.forEach((item) => observer.observe(item));
    }

    /* ---------- Tagline: words light up as they cross a line ---------- */

    function initializeTagline() {
        const words = document.querySelectorAll(".tagline-word");

        if (words.length === 0) {
            return;
        }

        if (reducedMotion || !("IntersectionObserver" in window)) {
            words.forEach((word) => word.classList.add("is-active"));
            return;
        }

        const observer = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    const passed =
                        entry.isIntersecting || entry.boundingClientRect.top < 0;

                    entry.target.classList.toggle("is-active", passed);
                });
            },
            { rootMargin: "0px 0px -35% 0px", threshold: 0 }
        );

        words.forEach((word) => observer.observe(word));
    }

    /* ---------- Drawn scenes: controller for games, window for apps ---------- */

    const svgNs = "http://www.w3.org/2000/svg";
    let padToken = 0;

    // Writes the game name into the scene as separate letters so they can pop in one by one.
    function buildPad(scene, name, version) {
        const text = name.slice(0, 12);
        const size = Math.min(34, Math.floor(250 / (text.length * 0.6)));
        const width = size * 0.6;
        const total = width * text.length;
        const start = 160 - total / 2;
        const letters = scene.querySelector(".pad-name");
        const bar = scene.querySelector(".pad-bar");
        const sub = scene.querySelector(".pad-sub");

        letters.replaceChildren();

        Array.from(text).forEach((character, index) => {
            const letter = document.createElementNS(svgNs, "text");

            letter.setAttribute("class", "pad-letter");
            letter.setAttribute("x", String(start + index * width));
            letter.setAttribute("y", "76");
            letter.setAttribute("font-size", String(size));
            letter.style.setProperty("--i", String(index));
            letter.textContent = character;
            letters.appendChild(letter);
        });

        bar.setAttribute("x", String(start));
        bar.setAttribute("width", String(total));
        sub.textContent = "v" + version + "  " + (scene.dataset.label || "Rust");
    }

    function stopPad(scene) {
        scene._padRun = null;
        clearTimeout(scene._padTimer);
        scene.classList.remove("is-out");
    }

    // Plays the sequence, holds the finished frame, fades out and plays again.
    function loopPad(scene, name, version) {
        const token = ++padToken;

        scene._padRun = token;
        clearTimeout(scene._padTimer);

        buildPad(scene, name, version);

        scene.classList.remove("is-out", "go");
        scene.getBoundingClientRect();
        scene.classList.add("go");

        if (reducedMotion) {
            return;
        }

        const sub = scene.querySelector(".pad-sub");

        sub.addEventListener(
            "animationend",
            () => {
                if (scene._padRun !== token || !scene.isConnected) {
                    return;
                }

                scene._padTimer = setTimeout(() => {
                    if (scene._padRun !== token || !scene.isConnected) {
                        return;
                    }

                    scene.classList.add("is-out");

                    scene._padTimer = setTimeout(() => {
                        if (scene._padRun === token && scene.isConnected) {
                            loopPad(scene, name, version);
                        }
                    }, 320);
                }, 1600);
            },
            { once: true }
        );
    }

    // Scenes placed directly in the page (touch lists and the game banner)
    // loop while they are on screen.
    function initializePadScenes() {
        const scenes = [...document.querySelectorAll(".pad-scene[data-pad-scene]")];

        if (scenes.length === 0 || !("IntersectionObserver" in window)) {
            scenes.forEach((scene) => {
                buildPad(scene, scene.dataset.name || "", scene.dataset.version || "0.1.0");
            });
            return;
        }

        const observer = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    const scene = entry.target;

                    if (entry.isIntersecting) {
                        loopPad(scene, scene.dataset.name || "", scene.dataset.version || "0.1.0");
                    } else {
                        stopPad(scene);
                    }
                });
            },
            { threshold: 0.3 }
        );

        scenes.forEach((scene) => observer.observe(scene));
    }

    /* ---------- Cursor preview on the game list ---------- */

    function initializeFloatPreview() {
        const card = document.querySelector("[data-float]");

        if (
            !card ||
            !window.Previews ||
            !window.matchMedia("(hover: hover) and (pointer: fine)").matches
        ) {
            return;
        }

        const canvas = card.querySelector("canvas");
        const scenes = card.querySelectorAll(".pad-scene");
        const label = card.querySelector(".float-label");
        const caption = card.querySelector(".float-caption");
        const api = window.Previews.create(canvas, "pong");
        const rows = document.querySelectorAll(".big-row");

        let x = 0;
        let y = 0;
        let targetX = 0;
        let targetY = 0;
        let pending = false;

        function move() {
            x += (targetX - x) * 0.18;
            y += (targetY - y) * 0.18;
            card.style.transform = "translate3d(" + x + "px," + y + "px,0)";

            if (Math.abs(targetX - x) > 0.5 || Math.abs(targetY - y) > 0.5) {
                requestAnimationFrame(move);
            } else {
                pending = false;
            }
        }

        function follow(event) {
            targetX = Math.min(event.clientX + 24, window.innerWidth - 360);
            targetY = Math.min(event.clientY - 90, window.innerHeight - 290);

            if (!pending) {
                pending = true;
                requestAnimationFrame(move);
            }
        }

        function show(row) {
            const active = card.querySelector(
                '.pad-scene[data-scene="' + row.dataset.kind + '"]'
            );

            // SVG elements have no hidden property, so the attribute is toggled directly.
            canvas.toggleAttribute("hidden", Boolean(active));
            scenes.forEach((scene) => {
                stopPad(scene);
                scene.toggleAttribute("hidden", scene !== active);
            });

            if (active) {
                loopPad(active, row.dataset.name, row.dataset.version || "0.1.0");
            } else {
                api.setKind(row.dataset.kind);
            }

            label.textContent = "Preview // " + row.dataset.name;
            caption.textContent = row.dataset.caption;
        }

        rows.forEach((row) => {
            row.addEventListener("pointerenter", (event) => {
                show(row);
                x = event.clientX + 24;
                y = event.clientY - 90;
                follow(event);
                card.classList.add("is-on");
            });

            row.addEventListener("pointermove", follow);

            row.addEventListener("pointerleave", () => {
                card.classList.remove("is-on");
                scenes.forEach(stopPad);
            });

            row.addEventListener("focus", () => show(row));
        });
    }

    /* ---------- Cursor glow ---------- */

    function initializeCursorGlow() {
        const supportsHover = window.matchMedia(
            "(hover: hover) and (pointer: fine)"
        ).matches;

        if (!supportsHover || reducedMotion) {
            return;
        }

        const glow = document.createElement("div");

        glow.className = "cursor-glow";
        glow.setAttribute("aria-hidden", "true");
        document.body.appendChild(glow);

        let x = window.innerWidth / 2;
        let y = window.innerHeight / 2;
        let targetX = x;
        let targetY = y;
        let pending = false;

        function move() {
            x += (targetX - x) * 0.14;
            y += (targetY - y) * 0.14;
            glow.style.transform = "translate3d(" + x + "px," + y + "px,0)";

            if (Math.abs(targetX - x) > 0.5 || Math.abs(targetY - y) > 0.5) {
                requestAnimationFrame(move);
            } else {
                pending = false;
            }
        }

        document.addEventListener(
            "pointermove",
            (event) => {
                targetX = event.clientX;
                targetY = event.clientY;
                glow.classList.add("is-on");

                if (!pending) {
                    pending = true;
                    requestAnimationFrame(move);
                }
            },
            { passive: true }
        );

        document.documentElement.addEventListener("pointerleave", () => {
            glow.classList.remove("is-on");
        });
    }

    /* ---------- Contact: builds a draft in the visitor's email app ---------- */

    function initializeContact() {
        const link = document.querySelector("[data-contact-email]");
        const form = document.querySelector("[data-contact-form]");

        if (!link) {
            return;
        }

        // The address is assembled here so it is not plain text in the page source.
        const address = link.dataset.user + "@" + link.dataset.domain;

        link.textContent = address;
        link.href = "mailto:" + address;

        const copyButton = document.querySelector("[data-copy-email]");
        const copyStatus = document.querySelector("[data-copy-status]");

        if (copyButton && copyStatus) {
            copyButton.addEventListener("click", async () => {
                try {
                    await navigator.clipboard.writeText(address);
                    copyStatus.textContent = "Email address copied.";
                } catch (_) {
                    copyStatus.textContent =
                        "Copy failed. Select the address above and copy it yourself.";
                }
            });
        }

        if (!form) {
            return;
        }

        const status = form.querySelector("[data-form-status]");

        function fieldError(name, message) {
            const input = form.elements[name];
            const error = form.querySelector('[data-error-for="' + name + '"]');

            if (!input || !error) {
                return;
            }

            error.textContent = message;
            error.hidden = message === "";
            input.setAttribute("aria-invalid", message === "" ? "false" : "true");

            if (message === "") {
                input.removeAttribute("aria-describedby");
            } else {
                error.id = "error-" + name;
                input.setAttribute("aria-describedby", error.id);
            }
        }

        form.addEventListener("input", (event) => {
            if (event.target.name === "name" || event.target.name === "message") {
                fieldError(event.target.name, "");
            }
        });

        form.addEventListener("submit", (event) => {
            event.preventDefault();

            const name = form.elements.name.value.trim();
            const subject = form.elements.subject.value.trim();
            const message = form.elements.message.value.trim();

            let firstInvalid = null;

            if (name === "") {
                fieldError("name", "Enter your name so I know who to reply to.");
                firstInvalid = firstInvalid || form.elements.name;
            }

            if (message.length < 10) {
                fieldError("message", "Write a message of at least 10 characters.");
                firstInvalid = firstInvalid || form.elements.message;
            }

            if (firstInvalid) {
                status.textContent = "";
                firstInvalid.focus();
                return;
            }

            const recipient = form.dataset.recipientName || "";
            const finalSubject = subject || "Hello " + recipient + ", a message from " + name;
            const body = message + "\n\n" + name;
            const encodedSubject = encodeURIComponent(finalSubject);
            const encodedBody = encodeURIComponent(body);

            // Web mail options work on computers that have no email app installed.
            const gmail = form.querySelector("[data-gmail]");
            const outlook = form.querySelector("[data-outlook]");
            const alternatives = form.querySelector("[data-alternatives]");
            const copyMessage = form.querySelector("[data-copy-message]");

            if (gmail) {
                gmail.href =
                    "https://mail.google.com/mail/?view=cm&fs=1&to=" +
                    encodeURIComponent(address) +
                    "&su=" + encodedSubject + "&body=" + encodedBody;
            }

            if (outlook) {
                outlook.href =
                    "https://outlook.live.com/mail/0/deeplink/compose?to=" +
                    encodeURIComponent(address) +
                    "&subject=" + encodedSubject + "&body=" + encodedBody;
            }

            if (copyMessage) {
                copyMessage.onclick = async () => {
                    const text =
                        "To: " + address + "\nSubject: " + finalSubject + "\n\n" + body;

                    try {
                        await navigator.clipboard.writeText(text);
                        status.textContent = "Message copied. Paste it into any email.";
                    } catch (_) {
                        status.textContent =
                            "Copy failed. Write to " + address + " from your own mailbox.";
                    }
                };
            }

            if (alternatives) {
                alternatives.hidden = false;
            }

            status.textContent =
                "Trying your email app. If nothing opens, use one of the options below.";

            window.location.href =
                "mailto:" + address +
                "?subject=" + encodedSubject +
                "&body=" + encodedBody;
        });
    }

    /* ---------- Game player: loads only after a click ---------- */

    function initializePlayers() {
        document.querySelectorAll("[data-game-player]").forEach((player) => {
            const screen = player.querySelector("[data-game-screen]");
            const button = player.querySelector("[data-game-play]");
            const source = player.dataset.src;

            if (!screen || !button || !source) {
                return;
            }

            button.addEventListener("click", () => {
                const frame = document.createElement("iframe");

                frame.src = source;
                frame.title = player.dataset.title || "Game";
                frame.allow = "fullscreen; gamepad; autoplay";
                frame.allowFullscreen = true;
                frame.setAttribute(
                    "sandbox",
                    "allow-scripts allow-pointer-lock allow-popups"
                );

                frame.addEventListener("error", () => {
                    const message = document.createElement("p");

                    message.className = "game-error";
                    message.textContent =
                        "The game did not load. It may be having a moment. Try opening it in a new tab.";
                    screen.replaceChildren(message);
                });

                screen.replaceChildren(frame);
                frame.focus();

                // The screen grows once the game starts, and fullscreen becomes available.
                const launcher = player.closest(".launcher");

                if (launcher) {
                    launcher.classList.add("is-playing");
                }

                player.scrollIntoView({
                    behavior: reducedMotion ? "auto" : "smooth",
                    block: "center",
                });
            });
        });

        document.querySelectorAll("[data-game-trigger]").forEach((trigger) => {
            trigger.addEventListener("click", () => {
                const player = document.querySelector("[data-game-player]");
                const play = player && player.querySelector("[data-game-play]");

                if (!player) {
                    return;
                }

                player.scrollIntoView({
                    behavior: reducedMotion ? "auto" : "smooth",
                    block: "center",
                });

                if (play) {
                    play.click();
                }
            });
        });
    }

    function initialize() {
        initializeTheme();
        initializeHeader();
        initializeMenu();
        initializeReveals();
        initializeTagline();
        initializeFloatPreview();
        initializePadScenes();
        initializeCursorGlow();
        initializeContact();
        initializePlayers();
    }

    if (document.readyState === "loading") {
        document.addEventListener("DOMContentLoaded", initialize, { once: true });
    } else {
        initialize();
    }
})();
