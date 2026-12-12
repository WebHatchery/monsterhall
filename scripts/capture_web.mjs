// Truly headless Monsterhall captures: the WebGL build runs in headless Chrome
// (`--headless=new`), so no OS window is ever created — unlike the native
// harness, which must open a real window and hide it again.
//
// Usage (from the game directory, after a wasm32 release build):
//   node scripts/capture_web.mjs town hatchery_full
//   node scripts/capture_web.mjs            # every verification scene
//
// The page is served from memory on loopback: an inline capture page plus the
// shared runtime scripts from Release/shared-assets/runtime and the wasm from
// the Cargo pool. Each scene loads with a cleared localStorage and a
// `monsterhall_capture_scene` key; the game seeds that scene through
// `Game::seed_capture_scene`, settles, and writes `monsterhall_capture_ready`.
// Chrome runs in a throwaway profile that is deleted afterwards.

import { spawn } from "node:child_process";
import { existsSync, readdirSync, statSync } from "node:fs";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// Optional interactive review on the same isolated capture canvas.
// Use four coordinates for a swipe from x,y to endX,endY.
// MH_TAPS="300,100 400,500" previews each touch in memory without replacing evidence.
const WIDTH = Number(process.env.MH_WIDTH || 1920);
const HEIGHT = Number(process.env.MH_HEIGHT || Math.round(WIDTH * 9 / 16));
const taps = process.env.MH_TAPS?.split(" ");
const SCENE_TIMEOUT_MS = 180_000;
const gameDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const workspaceDir = resolve(gameDir, "..");
const runtimeDir = join(workspaceDir, "Release", "shared-assets", "runtime");
const outDir = join(gameDir, "docs", "verification");
const chromePath =
  process.env.CHROME_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";

const ALL_SCENES = [
  "mainmenu", "town", "town_full", "planner_full", "guildhall", "guildhall_full",
  "contracts", "contracts_full", "contracts_deep_full", "contracts_paged_full",
  "hatchery", "hatchery_full", "hatchery_replacement_full", "expedition",
  "expedition_full", "expedition_deep_full", "expedition_roster_full", "journal", "journal_full",
  "journal_paged_full", "profile", "profile_full", "dayresults", "dayresults_full",
  "dayresults_deep", "dayresults_deep_full", "campaign_ending", "campaign_credits",
  "campaign_complete_journal", "campaign_complete_menu",
];

// Same plugin scripts, in the same order, as rust_management/web/index.template.html.
const RUNTIME_SCRIPTS = [
  "mq_js_bundle.js",
  "sapp_jsutils.js",
  "macroquad-gamepads-0.1.js",
  "quad-net.js",
  "storage.js",
  "clipboard.js",
];

const CAPTURE_PAGE = `<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>Monsterhall capture</title>
<style>html,body{margin:0;padding:0;overflow:hidden;background:#000}
canvas{display:block;width:${WIDTH}px;height:${HEIGHT}px}</style></head>
<body><canvas id="glcanvas" tabindex="0" width="${WIDTH}" height="${HEIGHT}"></canvas>
<script>
localStorage.clear();
localStorage.setItem("monsterhall_capture_scene",
  new URLSearchParams(location.search).get("scene") || "");
</script>
${RUNTIME_SCRIPTS.map((name) => `<script src="${name}"></script>`).join("\n")}
<script>load("monsterhall.wasm");</script>
</body></html>`;

function findWasm() {
  const poolDir = join(workspaceDir, "target", "pool");
  const candidates = existsSync(poolDir)
    ? readdirSync(poolDir).map((slot) =>
        join(poolDir, slot, "wasm32-unknown-unknown", "release", "monsterhall.wasm"))
    : [];
  const built = candidates.filter(existsSync);
  if (built.length === 0) {
    throw new Error("No wasm32 release build found; run scripts/capture_web.ps1 to build it.");
  }
  return built.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
}

async function startServer(wasmPath) {
  const files = new Map([["/monsterhall.wasm", { path: wasmPath, type: "application/wasm" }]]);
  for (const name of RUNTIME_SCRIPTS) {
    const path = join(runtimeDir, name);
    if (!existsSync(path)) throw new Error(`Missing shared runtime script: ${path}`);
    files.set(`/${name}`, { path, type: "text/javascript" });
  }
  const server = createServer(async (request, response) => {
    const url = new URL(request.url, "http://127.0.0.1");
    if (url.pathname === "/" || url.pathname === "/index.html") {
      response.writeHead(200, { "content-type": "text/html" });
      response.end(CAPTURE_PAGE);
      return;
    }
    const file = files.get(url.pathname);
    if (!file) {
      response.writeHead(404);
      response.end();
      return;
    }
    response.writeHead(200, { "content-type": file.type });
    response.end(await readFile(file.path));
  });
  await new Promise((resolveListen) => server.listen(0, "127.0.0.1", resolveListen));
  return server;
}

async function main() {
  const scenes = process.argv.slice(2).length > 0 ? process.argv.slice(2) : ALL_SCENES;
  if (!existsSync(chromePath)) throw new Error(`Chrome not found at ${chromePath}`);
  const wasmPath = findWasm();
  console.log(`wasm: ${wasmPath}`);

  const server = await startServer(wasmPath);
  const baseUrl = `http://127.0.0.1:${server.address().port}/`;
  const userDataDir = await mkdtemp(join(tmpdir(), "monsterhall-capture-chrome-"));
  const chrome = spawn(chromePath, [
    "--headless=new",
    "--remote-debugging-address=127.0.0.1",
    "--remote-debugging-port=0",
    `--user-data-dir=${userDataDir}`,
    `--window-size=${WIDTH},${HEIGHT}`,
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--disable-background-networking",
    "--disable-extensions",
    "--disable-sync",
    "--mute-audio",
    "--no-first-run",
    "--hide-scrollbars",
    "about:blank",
  ], { stdio: ["ignore", "ignore", "pipe"] });

  try {
    const port = await waitForDevToolsPort(chrome);
    const endpoint = await openTarget(port);
    const cdp = await CdpClient.connect(endpoint.webSocketDebuggerUrl);
    // Page exceptions fail the scene; console errors (miniquad logs GL
    // warnings there) are reported once each but do not.
    const problems = [];
    const consoleErrors = new Set();
    cdp.on("Runtime.exceptionThrown", (params) =>
      problems.push(params.exceptionDetails?.exception?.description ?? params.exceptionDetails?.text));
    cdp.on("Runtime.consoleAPICalled", (params) => {
      if (params.type === "error") {
        consoleErrors.add(params.args.map((arg) => arg.value ?? arg.description).join(" "));
      }
    });
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false,
    });

    for (const scene of scenes) {
      problems.length = 0;
      consoleErrors.clear();
      const started = Date.now();
      const loaded = cdp.waitFor("Page.loadEventFired");
      await cdp.send("Page.navigate", { url: `${baseUrl}?scene=${encodeURIComponent(scene)}` });
      await loaded;
      await waitForReady(cdp, scene, problems);
      if (taps) {
        await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true });
        for (const point of taps) {
          if (point !== "view") {
            const [x, y, endX, endY] = point.split(",").map(Number);
            await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
            await wait(100);
            if (endY !== undefined) {
              for (let step = 1; step <= 10; step++) {
                const touchPoints = [{ x: x + (endX - x) * step / 10, y: y + (endY - y) * step / 10 }];
                await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints });
                await wait(35);
              }
              await wait(150);
            }
            await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
            await wait(450);
          }
          const preview = await cdp.send("Page.captureScreenshot", {
            format: "jpeg", quality: 85,
            clip: { x: 0, y: 0, width: WIDTH, height: HEIGHT, scale: Number(process.env.MH_PREVIEW || 800) / WIDTH },
          });
          console.log("preview " + preview.data);
          if (problems.length) throw new Error(problems.join("\n"));
        }
        continue;
      }
      const shot = await cdp.send("Page.captureScreenshot", {
        format: "png",
        fromSurface: true,
        clip: { x: 0, y: 0, width: WIDTH, height: HEIGHT, scale: 1 },
      });
      const path = join(outDir, `ui_${scene}.png`);
      await writeFile(path, Buffer.from(shot.data, "base64"));
      console.log(`Captured ${path} (${((Date.now() - started) / 1000).toFixed(1)}s)`);
      for (const message of consoleErrors) console.log(`  console error: ${message}`);
    }
  } finally {
    const closed = new Promise(resolve => chrome.once("close", resolve));
    if (chrome.exitCode === null && chrome.signalCode === null) {
      chrome.kill();
      await closed;
    }
    server.close();
    await wait(500);
    await rm(userDataDir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}

async function waitForReady(cdp, scene, problems) {
  const deadline = Date.now() + SCENE_TIMEOUT_MS;
  while (Date.now() < deadline) {
    const result = await cdp.send("Runtime.evaluate", {
      returnByValue: true,
      expression: `localStorage.getItem("monsterhall_capture_ready")`,
    });
    if (result.result?.value === scene) return;
    if (problems.length > 0) {
      throw new Error(`Scene '${scene}' failed in the page:\n${problems.join("\n")}`);
    }
    await wait(250);
  }
  throw new Error(`Scene '${scene}' did not report ready within ${SCENE_TIMEOUT_MS / 1000}s.`);
}

function waitForDevToolsPort(chrome) {
  return new Promise((resolvePort, rejectPort) => {
    let buffer = "";
    const timer = setTimeout(() => rejectPort(new Error("Chrome did not report a DevTools port.")), 30_000);
    chrome.stderr.on("data", (chunk) => {
      buffer += chunk.toString();
      const match = buffer.match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)\//);
      if (match) {
        clearTimeout(timer);
        resolvePort(Number(match[1]));
      }
    });
    chrome.on("exit", (code) => rejectPort(new Error(`Chrome exited early (code ${code}).`)));
  });
}

async function openTarget(port) {
  const response = await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" });
  if (!response.ok) throw new Error(`Could not open a Chrome tab (${response.status}).`);
  return response.json();
}

function wait(ms) {
  return new Promise((resolveWait) => setTimeout(resolveWait, ms));
}

class CdpClient {
  static async connect(url) {
    const socket = new WebSocket(url);
    await new Promise((resolveOpen, rejectOpen) => {
      socket.addEventListener("open", resolveOpen, { once: true });
      socket.addEventListener("error", rejectOpen, { once: true });
    });
    return new CdpClient(socket);
  }

  constructor(socket) {
    this.socket = socket;
    this.nextId = 1;
    this.pending = new Map();
    this.waiters = new Map();
    this.listeners = new Map();
    socket.addEventListener("message", (event) => this.handleMessage(event));
  }

  send(method, params = {}) {
    const id = this.nextId++;
    this.socket.send(JSON.stringify({ id, method, params }));
    return new Promise((resolveSend, rejectSend) => {
      this.pending.set(id, { resolve: resolveSend, reject: rejectSend, method });
    });
  }

  waitFor(method) {
    return new Promise((resolveWait) => {
      const waiters = this.waiters.get(method) ?? [];
      waiters.push(resolveWait);
      this.waiters.set(method, waiters);
    });
  }

  on(method, listener) {
    const listeners = this.listeners.get(method) ?? [];
    listeners.push(listener);
    this.listeners.set(method, listeners);
  }

  handleMessage(event) {
    const message = JSON.parse(event.data);
    if (message.id) {
      const pending = this.pending.get(message.id);
      if (!pending) return;
      this.pending.delete(message.id);
      if (message.error) pending.reject(new Error(`${pending.method}: ${message.error.message}`));
      else pending.resolve(message.result ?? {});
      return;
    }
    for (const listener of this.listeners.get(message.method) ?? []) listener(message.params ?? {});
    const waiters = this.waiters.get(message.method);
    if (waiters?.length) waiters.shift()(message.params ?? {});
  }
}

main().catch((error) => {
  console.error(error.message ?? error);
  process.exit(1);
});
