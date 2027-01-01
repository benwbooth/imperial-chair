from pathlib import Path
import tempfile, subprocess, shutil, os, re, sys

here = Path(__file__).resolve().parent
bridge = Path(os.getenv("BENUI_WEB", here.parent.parent / "home-services" / "benui"))
web = here.parent / "crates" / "web"
out = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else web
out.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory() as tmp:
    shutil.copy(here / "shell.ben", tmp)
    subprocess.run(
        [
            shutil.which("ben") or Path.home() / ".local/bin/ben",
            "lang",
            "build",
            "shell.ben",
            "shell",
        ],
        cwd=tmp,
        check=True,
    )
    page = subprocess.check_output([Path(tmp) / "shell"], cwd=tmp, text=True)
    body = re.sub(' style="[^"]*"', "", page.split("<body>")[1].split("<script")[0])
    login, nav = body.split('<div class="ben-row ben-responsive" id="nav">')
    login = (
        login.split('id="login">')[1]
        .removesuffix("</div>")
        .replace(
            'type="text" class="ben-input" id="password"',
            'type="password" required id="password" autocomplete="current-password" aria-label="Password"',
        )
        .replace(
            'type="button" class="ben-btn" id="submit"',
            'type="submit" class="primary" id="submit"',
        )
    )
    nav = (
        nav.replace('class="ben-btn"', 'class="nav-item"')
        .replace(
            '</div><button type="button" class="nav-item" id="control"',
            '</div><template><button type="button" class="control"',
        )
        .removesuffix("</div>")
    )
    assert 'type="password"' in login and 'class="control"' in nav
    import json, html

    raw = (here.parent / "src/crates/protocol/src/commands.ben").read_text()
    programs = []
    for record in re.findall(r"AutoProgramMeta \{ id: (.*?) \}", raw):
        entry = {"id": int(record.split(",")[0])}
        entry.update(dict(re.findall(r'(\w+): "([^"]*)"', record)))
        programs.append(entry)
    assert len(programs) > 10 and all("name" in p for p in programs)
    programs = html.escape(json.dumps(programs, ensure_ascii=False))
    login = login.replace(
        'id="username"',
        'id="username" required autocomplete="username" aria-label="Username"',
    )
    page = (
        (here / "head.html").read_text()
        + f"""<body>
    <div id="auth" hidden><form id="login" class="card" method="post">{login}</form></div>
    <div id="app" hidden><header><strong>Ultra Imperial</strong><span id="connection"></span><button id="stop" class="btn danger">Stop all</button></header>
    <div id="nav">{nav}</template><p id="telemetry"></p><p id="warning"></p><main id="content"></main></div>
    <p id="status" role="status">Connecting…</p><dialog id="sheet"></dialog><div hidden id="programs">{programs}</div>
    <script type="module" src="/benui.js" data-wasm="/imperial.ben.wasm"></script>"""
    )
    subprocess.run(
        [
            sys.executable,
            bridge / "compile.py",
            Path(tmp) / "imperial.ben.wasm",
            here / "app.ben",
            here / "views.ben",
        ],
        check=True,
    )
    for name in ["benui.js", "imperial.ben.wasm"]:
        shutil.copyfile(Path(tmp) / name, out / name)
    if out != web:
        shutil.copyfile(web / "style.css", out / "style.css")
    shutil.copyfile(here / "layout.css", out / "imperial.css")
    (out / "benui.html").write_text(page)
