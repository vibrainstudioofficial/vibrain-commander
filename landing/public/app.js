(() => {
  // 1. Light / Dark Theme Toggle (persisted)
  const root = document.documentElement;
  const saved = localStorage.getItem("vc-theme");
  if (saved === "light" || saved === "dark") {
    root.setAttribute("data-theme", saved);
  }
  const sunIcon = document.getElementById("icon-sun");
  const moonIcon = document.getElementById("icon-moon");
  function syncThemeIcons() {
    const isLight = root.getAttribute("data-theme") === "light";
    sunIcon.style.display = isLight ? "none" : "block";
    moonIcon.style.display = isLight ? "block" : "none";
  }
  syncThemeIcons();
  document.getElementById("theme-toggle").addEventListener("click", () => {
    const next = root.getAttribute("data-theme") === "light" ? "dark" : "light";
    root.setAttribute("data-theme", next);
    localStorage.setItem("vc-theme", next);
    syncThemeIcons();
  });

  // 2. Hydrate Latest GitHub Release via Cloudflare Worker Edge API
  function fmtMB(bytes) {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }
  fetch("/api/latest-release")
    .then((r) => (r.ok ? r.json() : null))
    .then((rel) => {
      if (!rel || !rel.version) return;
      const ver = rel.version;
      const cleanVer = ver.replace(/^v/, "");
      document.getElementById("nav-version").textContent = ver;
      document.getElementById("hero-version").textContent = ver;
      if (rel.setup_size) {
        document.getElementById("hero-setup-size").textContent = fmtMB(rel.setup_size);
        document.getElementById("dl-setup-size").textContent = fmtMB(rel.setup_size);
      }
      if (rel.portable_size) {
        document.getElementById("hero-portable-size").textContent = fmtMB(rel.portable_size);
        document.getElementById("dl-portable-size").textContent = fmtMB(rel.portable_size);
      }
      document.getElementById("dl-setup-name").textContent =
        `VibrainCommander-${cleanVer}-win64-setup.exe`;
      document.getElementById("dl-portable-name").textContent =
        `VibrainCommander-${cleanVer}-win64-portable.zip`;
      if (rel.checksums_url) {
        document.getElementById("hero-checksums").href = rel.checksums_url;
      }
    })
    .catch(() => {});

  // 3. Interactive Dual-Pane Preview Simulator
  const leftFiles = [
    { name: "..", size: "Up", date: "---- -- -- --:--", cls: "ico-up" },
    { name: "assets", size: "Folder", date: "2026-12-13 10:52", cls: "ico-dir" },
    { name: "src", size: "Folder", date: "2026-12-13 10:48", cls: "ico-dir" },
    { name: "Cargo.toml", size: "1.1 KB", date: "2026-12-13 11:09", cls: "ico-code" },
    { name: "commander.exe", size: "7.58 MB", date: "2026-12-13 11:05", cls: "ico-exec" },
    { name: "release-win64.zip", size: "3.51 MB", date: "2026-12-13 11:13", cls: "ico-arch" },
  ];
  const rightFiles = [
    { name: "..", size: "Up", date: "---- -- -- --:--", cls: "ico-up" },
    { name: "releases", size: "Folder", date: "2026-12-13 09:40", cls: "ico-dir" },
    { name: "nginx.conf", size: "2.4 KB", date: "2026-12-12 21:15", cls: "ico-code" },
    { name: "deploy.sh", size: "890 B", date: "2026-12-12 20:05", cls: "ico-exec" },
    { name: "backup.tar.gz", size: "48.2 MB", date: "2026-12-11 04:00", cls: "ico-arch" },
  ];

  const demoState = { active: "left", cursor: { left: 4, right: 2 } };
  const paneLeft = document.getElementById("demo-pane-left");
  const paneRight = document.getElementById("demo-pane-right");
  const toastEl = document.getElementById("demo-toast");
  let toastTimer = null;

  function showToast(msg) {
    toastEl.textContent = msg;
    toastEl.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toastEl.hidden = true; }, 2800);
  }

  function renderDemo() {
    paneLeft.classList.toggle("active", demoState.active === "left");
    paneRight.classList.toggle("active", demoState.active === "right");
    document.getElementById("demo-cmd-path").textContent =
      demoState.active === "left" ? "D:\\project\\vibrain-commander" : "/var/www/app";

    renderRows("demo-rows-left", leftFiles, "left", "demo-footer-left");
    renderRows("demo-rows-right", rightFiles, "right", "demo-footer-right");
  }

  function renderRows(containerId, items, side, footerId) {
    const el = document.getElementById(containerId);
    el.innerHTML = "";
    items.forEach((item, idx) => {
      const row = document.createElement("div");
      row.className = "demo-row" + (demoState.cursor[side] === idx ? " cursor" : "");
      row.innerHTML = `<span class="ico ${item.cls}"></span><span>${item.name}</span><span class="sz">${item.size}</span><span class="dt">${item.date}</span>`;
      row.addEventListener("click", () => {
        demoState.active = side;
        demoState.cursor[side] = idx;
        renderDemo();
      });
      el.appendChild(row);
    });
    const cur = items[demoState.cursor[side]];
    document.getElementById(footerId).textContent = `${cur.name} · ${cur.size} · ${cur.date}`;
  }
  renderDemo();

  document.querySelectorAll("[data-demo-action]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const act = btn.getAttribute("data-demo-action");
      const curItems = demoState.active === "left" ? leftFiles : rightFiles;
      const cur = curItems[demoState.cursor[demoState.active]];
      const messages = {
        copy: demoState.active === "left"
          ? `↑ Uploading ${cur.name} → SFTP /var/www/app...`
          : `↓ Downloading ${cur.name} → D:\\project\\vibrain-commander...`,
        move: `Moving ${cur.name} across panels...`,
        view: `F3 Viewer: opened ${cur.name} (Text/Hex)`,
        edit: `F4 Edit: launching editor for ${cur.name}`,
        mkdir: `F7 New Folder dialog ready`,
        delete: `F8 Confirm delete for ${cur.name}`,
        sftp: `SFTP Site Manager (Ctrl+K): connected to prod.vibrain.id`,
        swap: `Swapped Left ↔ Right panels (Ctrl+U)`,
        refresh: `Refreshed active panel (Ctrl+R)`,
        help: `F1 Shortcuts & Help opened`,
        quit: `F10 Quit Vibrain Commander confirmation`,
      };
      if (act === "swap") {
        demoState.active = demoState.active === "left" ? "right" : "left";
        renderDemo();
      }
      showToast(messages[act] || "Action triggered");
    });
  });

  // 4. Keybindings Cheat Sheet Tabs
  const shortcuts = {
    fkeys: [
      ["F1", "Open Keyboard Shortcuts & Help"],
      ["F2", "Quick Actions Menu (Terminal, Copy Path, Calc Folder Size, SFTP)"],
      ["F3", "Built-in Text & Hex File Viewer (local & remote SFTP)"],
      ["F4 / Shift+F4", "Edit file / Create & edit new file in external editor"],
      ["F5", "Copy (Local ↔ Local, Upload to SFTP, or Download from SFTP)"],
      ["F6 / Shift+F6", "Move across panels / Quick Rename in place"],
      ["F7", "Create New Folder (supports nested paths like a/b/c)"],
      ["F8 / Shift+F8", "Move to Windows Recycle Bin / Permanent Delete"],
      ["F10", "Quit Vibrain Commander"],
    ],
    nav: [
      ["Tab", "Switch active panel (Left ↔ Right)"],
      ["Enter / Backspace", "Open folder or file / Go up to parent directory"],
      ["Alt+F1 / Alt+F2", "Drive Picker with volume labels & storage bars"],
      ["Ctrl+K", "Open SFTP Site Manager / Quick Connect"],
      ["Ctrl+U / Alt+S", "Swap panels / Sync opposite panel directory"],
      ["Ctrl+R / Ctrl+\\", "Refresh panel / Jump directly to root"],
      ["Ctrl+F3 .. Ctrl+F7", "Sort by Name, Extension, Modified, Size, Unsorted"],
      ["Ctrl+H / /", "Toggle Hidden & System files / Quick Filter"],
    ],
    select: [
      ["Insert / Space / Right-Click", "Toggle item selection & move cursor down"],
      ["+ / -", "Select or unselect group by wildcard (e.g. *.rs, *.zip)"],
      ["*", "Invert file selection in active panel"],
      ["Ctrl+A", "Select all items in active panel"],
      ["Ctrl+Enter", "Insert highlighted filename into command bar"],
      ["Ctrl+Shift+C", "Copy full local or remote path to clipboard"],
      ["Alt+Up / Alt+Down", "Browse command bar history"],
    ],
  };

  const scList = document.getElementById("shortcut-list");
  function renderShortcuts(key) {
    scList.innerHTML = shortcuts[key]
      .map(
        ([k, d]) =>
          `<div class="sc-row"><span class="sc-key">${k}</span><span class="sc-desc">${d}</span></div>`
      )
      .join("");
  }
  renderShortcuts("fkeys");
  document.querySelectorAll(".tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      document.querySelectorAll(".tab").forEach((t) => {
        t.classList.remove("active");
        t.setAttribute("aria-selected", "false");
      });
      tab.classList.add("active");
      tab.setAttribute("aria-selected", "true");
      renderShortcuts(tab.getAttribute("data-tab"));
    });
  });

  // 5. Copy Build Command Button
  const copyBtn = document.getElementById("copy-build-btn");
  copyBtn.addEventListener("click", () => {
    const cmd = document.getElementById("build-cmd").textContent;
    navigator.clipboard?.writeText(cmd).then(() => {
      const prev = copyBtn.textContent;
      copyBtn.textContent = "Copied!";
      setTimeout(() => { copyBtn.textContent = prev; }, 1800);
    });
  });
})();
