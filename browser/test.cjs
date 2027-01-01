const { chromium } = require("playwright"),
  { spawn } = require("node:child_process"),
  fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  net = require("node:net"),
  assert = require("node:assert/strict"),
  { once } = require("node:events");
const live = process.argv.includes("--live"),
  assets = process.env.CHAIR_TEST_WEB || path.join(__dirname, "../crates/web");
async function test() {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "chair-test-")),
    password = require("node:crypto").randomUUID();
  let server, b;
  try {
    let origin = "https://imperial.benwbooth-nixos.duckdns.org";
    if (!live) {
      const socket = net.createServer().listen(0, "127.0.0.1");
      await once(socket, "listening");
      const port = socket.address().port;
      socket.close();
      await once(socket, "close");
      origin = "http://127.0.0.1:" + port;
      const env = Object.fromEntries(
        Object.entries(process.env).filter(([k]) => !k.startsWith("IMPERIAL_")),
      );
      server = spawn(
        process.env.CHAIR_TEST_BIN ||
          path.join(os.homedir(), ".local/bin/imperial-server"),
        [
          "--demo",
          "--read-only",
          "--bind",
          "127.0.0.1",
          "--port",
          String(port),
          "--static-dir",
          assets,
          "--data-dir",
          tmp,
        ],
        {
          cwd: tmp,
          env: {
            ...env,
            HOME: tmp,
            IMPERIAL_USERNAME: "sample",
            IMPERIAL_PASSWORD: password,
          },
          stdio: "ignore",
        },
      );
      await once(server, "spawn");
      for (let i = 0; i < 100; i++) {
        if (server.exitCode !== null) throw Error("Simulator exited");
        if (
          await fetch(origin).then(
            (r) => r.ok,
            () => false,
          )
        )
          break;
        await new Promise((r) => setTimeout(r, 100));
      }
    }
    b = await chromium.launch({ executablePath: process.env.CHROMIUM });
    const p = await b.newPage(),
      errors = [],
      scripts = [],
      actions = [];
    p.setDefaultTimeout(5500);
    p.on("pageerror", (e) => {
      errors.push(e.message);
      console.error(e.message);
    });
    p.on("request", (r) => {
      if (r.resourceType() === "script")
        scripts.push(new URL(r.url()).pathname);
      if (r.url().endsWith("/api/action")) actions.push(r.postDataJSON());
    });
    await p.goto(origin);
    await p.waitForSelector("#login:visible");
    assert.equal(await p.getAttribute("#password", "type"), "password");
    assert.deepEqual(scripts, ["/benui.js"]);
    for (const f of ["benui.js", "imperial.ben.wasm", "imperial.css"]) {
      const r = await p.request.get(origin + "/" + f);
      assert.ok(
        (await r.body()).equals(fs.readFileSync(path.join(assets, f))),
        f,
      );
    }
    if (live) {
      console.log("Imperial public login and bridge passed");
      return;
    }
    await p.fill("#username", "sample");
    await p.fill("#password", password);
    await p.click("#submit");
    await p.waitForSelector("#telemetry:not(:empty)");
    const snap = async () =>
      await (await p.request.get(origin + "/api/snapshot")).json();
    assert.equal((await snap()).demo_mode, true);
    assert.equal((await snap()).read_only, true);
    await p.click("button:text('Power')");
    assert.equal(actions.length, 0);
    await p.click("#device");
    p.on("dialog", (d) => d.accept());
    await p.click("button:text('Enable chair control')");
    await p.waitForSelector("#connection:text('Control enabled')");
    await p.click("#home");
    const send = async (selector) => {
      const response = p.waitForResponse((r) =>
        r.url().endsWith("/api/action"),
      );
      await p.click(selector);
      const res = await response;
      assert.ok(res.ok(), selector + " " + res.status());
    };
    await send("button:text('Power')");
    await p.waitForSelector("#telemetry:text('Power on')");
    const hold = p.getByText("Backrest up", { exact: true });
    await hold.hover();
    await p.mouse.down();
    await p.mouse.up();
    await p.waitForTimeout(320);
    const move = actions
      .filter((x) => x.command?.type === "actuator")
      .map((x) => x.command.direction);
    assert.equal(move[0], "up_or_extend");
    assert.equal(move.at(-1), "stop");
    await send("#stop");
    assert.ok(actions.some((x) => x.action === "emergency_stop"));
    await p.click("#manual");
    await p.waitForSelector("button:text('knead')");
    await p.click("#auto");
    await p.waitForSelector("button:text('Start program')");
    await p.click("#routines");
    await p.click("button:text('New routine')");
    await p.waitForSelector("#sheet textarea");
    await send("button:text('Save routine')");
    await p.waitForSelector("#sheet", { state: "hidden" });
    await p.click("#device");
    await p.click("button:text('Sign out')");
    await p.waitForSelector("#login:visible");
    assert.deepEqual(errors, []);
    console.log(
      "Imperial simulator login, read-only guard, power, actuator release, stop, programs and routine save passed",
    );
  } finally {
    if (b) await b.close();
    if (server?.pid && server.exitCode === null && server.kill())
      await once(server, "exit");
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}
test().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
