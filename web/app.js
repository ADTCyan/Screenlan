(() => {
  const STORAGE_KEY = "screenlan_recent_hosts";

  const connectView = document.getElementById("connect-view");
  const viewerView = document.getElementById("viewer-view");
  const connectForm = document.getElementById("connect-form");
  const hostInput = document.getElementById("host-input");
  const portInput = document.getElementById("port-input");
  const connectError = document.getElementById("connect-error");
  const httpsWarning = document.getElementById("https-warning");
  const switchHttpBtn = document.getElementById("switch-http-btn");
  const recentContainer = document.getElementById("recent-container");
  const recentList = document.getElementById("recent-list");

  const hud = document.getElementById("hud");
  const statusDot = document.getElementById("status-dot");
  const endpointLabel = document.getElementById("endpoint-label");
  const statRes = document.getElementById("stat-res");
  const statFps = document.getElementById("stat-fps");
  const statRtt = document.getElementById("stat-rtt");
  const statBitrate = document.getElementById("stat-bitrate");

  const monitorSelect = document.getElementById("monitor-select");
  const fpsSelect = document.getElementById("fps-select");
  const scaleSelect = document.getElementById("scale-select");
  const qualityRange = document.getElementById("quality-range");
  const qualityValue = document.getElementById("quality-value");
  const fitBtn = document.getElementById("fit-btn");
  const fullscreenBtn = document.getElementById("fullscreen-btn");
  const disconnectBtn = document.getElementById("disconnect-btn");

  const canvas = document.getElementById("screen-canvas");
  const ctx = canvas.getContext("2d", { alpha: false, desynchronized: true });
  const overlayStatus = document.getElementById("overlay-status");
  const overlayMessage = document.getElementById("overlay-message");

  let ws = null;
  let currentHost = "";
  let currentPort = 9876;
  let intentionalClose = false;
  let hasConnectedOnce = false;
  let failedAttempts = 0;
  let reconnectTimer = null;
  let pingInterval = null;
  let statsInterval = null;
  let hudHideTimer = null;
  let wakeLock = null;

  // Rendering & stats state
  let isDecoding = false;
  let pendingFrame = null;
  let framesInWindow = 0;
  let bytesInWindow = 0;
  let lastRttMs = null;

  // --- HTTPS Mixed Content Warning ---
  if (window.location.protocol === "https:") {
    httpsWarning.classList.remove("hidden");
    switchHttpBtn.addEventListener("click", () => {
      window.location.href = window.location.href.replace(/^https:/, "http:");
    });
  }

  // --- Recent hosts management ---
  function loadRecents() {
    try {
      const list = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
      return Array.isArray(list) ? list : [];
    } catch {
      return [];
    }
  }

  function saveRecent(host, port) {
    const entry = `${host}:${port}`;
    const list = loadRecents().filter((x) => x !== entry);
    list.unshift(entry);
    localStorage.setItem(STORAGE_KEY, JSON.stringify(list.slice(0, 5)));
    renderRecents();
  }

  function renderRecents() {
    const list = loadRecents();
    if (!list.length) {
      recentContainer.classList.add("hidden");
      return;
    }
    recentContainer.classList.remove("hidden");
    recentList.innerHTML = "";
    for (const item of list) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "recent-chip";
      btn.textContent = item;
      btn.addEventListener("click", () => {
        const [h, p] = item.split(":");
        hostInput.value = h;
        portInput.value = p || "9876";
        startConnection(h, Number(p || 9876));
      });
      recentList.appendChild(btn);
    }
  }

  // Pre-fill last used host, URL params (?host=192.168.1.42&port=9876),
  // or auto-connect when served directly by screenlan-sender (http://<LAN-IP>:<port>/)
  const urlParams = new URLSearchParams(window.location.search);
  const isLocalSenderHost =
    window.location.hostname &&
    window.location.hostname !== "screenlan.adt-app.fr" &&
    window.location.port &&
    window.location.port !== "80" &&
    window.location.port !== "443";

  if (urlParams.get("host")) {
    hostInput.value = urlParams.get("host");
    if (urlParams.get("port")) portInput.value = urlParams.get("port");
  } else if (isLocalSenderHost) {
    hostInput.value = window.location.hostname;
    portInput.value = window.location.port;
  } else {
    const recents = loadRecents();
    if (recents.length) {
      const [h, p] = recents[0].split(":");
      hostInput.value = h;
      portInput.value = p || "9876";
    }
  }
  renderRecents();

  if (isLocalSenderHost) {
    startConnection(window.location.hostname, Number(window.location.port));
  }

  // --- Form submission ---
  connectForm.addEventListener("submit", (e) => {
    e.preventDefault();
    let rawHost = hostInput.value.trim().replace(/^https?:\/\//, "").replace(/^wss?:\/\//, "").replace(/\/.*$/, "");
    let port = Number(portInput.value) || 9876;

    // Allow pasting "192.168.1.42:9876" directly in the IP field
    if (rawHost.includes(":")) {
      const parts = rawHost.split(":");
      rawHost = parts[0];
      const parsedPort = Number(parts[1]);
      if (parsedPort > 0 && parsedPort <= 65535) {
        port = parsedPort;
        portInput.value = String(port);
      }
    }

    if (!rawHost) {
      showConnectError("Veuillez saisir une adresse IP locale valide.");
      return;
    }

    hostInput.value = rawHost;
    startConnection(rawHost, port);
  });

  function showConnectError(msg) {
    connectError.textContent = msg;
    connectError.classList.remove("hidden");
  }

  function clearConnectError() {
    connectError.classList.add("hidden");
  }

  // --- WebSocket Connection ---
  function startConnection(host, port, isRetry = false) {
    clearConnectError();
    currentHost = host;
    currentPort = port;
    intentionalClose = false;
    if (!isRetry) {
      hasConnectedOnce = false;
      failedAttempts = 0;
    }

    const wsUrl = `ws://${host}:${port}/ws`;
    endpointLabel.textContent = `${host}:${port}`;

    try {
      ws = new WebSocket(wsUrl);
    } catch (err) {
      showConnectError(
        `Impossible d'ouvrir la connexion WebSocket (${err.message}). Si la page est en HTTPS, ouvrez directement http://${host}:${port}/.`
      );
      return;
    }

    ws.binaryType = "arraybuffer";

    connectView.classList.add("hidden");
    viewerView.classList.remove("hidden");
    showOverlay(`Connexion à ${host}:${port}…`);
    statusDot.classList.add("reconnecting");

    ws.onopen = () => {
      hasConnectedOnce = true;
      failedAttempts = 0;
      saveRecent(host, port);
      hideOverlay();
      statusDot.classList.remove("reconnecting");
      requestWakeLock();
      scheduleHudHide();

      clearInterval(pingInterval);
      pingInterval = setInterval(() => {
        if (ws && ws.readyState === WebSocket.OPEN) {
          ws.send(JSON.stringify({ type: "ping", t: Date.now() }));
        }
      }, 2000);

      clearInterval(statsInterval);
      framesInWindow = 0;
      bytesInWindow = 0;
      statsInterval = setInterval(() => {
        statFps.textContent = `${framesInWindow} FPS`;
        const mbps = (bytesInWindow * 8) / 1_000_000;
        statBitrate.textContent = `${mbps.toFixed(1)} Mbps`;
        statRtt.textContent = lastRttMs !== null ? `${lastRttMs} ms` : "-- ms";
        framesInWindow = 0;
        bytesInWindow = 0;
      }, 1000);
    };

    ws.onmessage = (event) => {
      if (typeof event.data === "string") {
        handleControlMessage(event.data);
      } else if (event.data instanceof ArrayBuffer) {
        bytesInWindow += event.data.byteLength;
        enqueueFrame(event.data);
      }
    };

    ws.onerror = () => {
      // Handled cleanly in onclose so we can distinguish initial failure vs mid-stream disconnect
    };

    ws.onclose = () => {
      clearInterval(pingInterval);
      clearInterval(statsInterval);
      if (intentionalClose) {
        return;
      }

      if (!hasConnectedOnce) {
        failedAttempts += 1;
        if (failedAttempts >= 2) {
          viewerView.classList.add("hidden");
          connectView.classList.remove("hidden");
          showConnectError(
            `Impossible de joindre ${host}:${port}. Vérifiez que « Démarrer la diffusion » est actif sur le PC émetteur, que le pare-feu autorise le port ${port} (réseau Privé et Public), ou ouvrez directement http://${host}:${port}/.`
          );
          return;
        }
        statusDot.classList.add("reconnecting");
        showOverlay(`Tentative de connexion à ${host}:${port}…`);
      } else {
        statusDot.classList.add("reconnecting");
        showOverlay(`Connexion interrompue — reconnexion à ${host}:${port}…`);
      }

      clearTimeout(reconnectTimer);
      reconnectTimer = setTimeout(() => {
        if (!intentionalClose) {
          startConnection(currentHost, currentPort, true);
        }
      }, 2000);
    };
  }

  function handleControlMessage(text) {
    try {
      const msg = JSON.parse(text);
      if (msg.type === "pong" && typeof msg.t === "number") {
        lastRttMs = Math.max(0, Date.now() - msg.t);
      } else if (msg.type === "hello") {
        if (Array.isArray(msg.monitors)) {
          monitorSelect.innerHTML = "";
          for (const m of msg.monitors) {
            const opt = document.createElement("option");
            opt.value = String(m.index);
            opt.textContent = `${m.name} (${m.width}×${m.height})`;
            monitorSelect.appendChild(opt);
          }
        }
        if (msg.config) {
          monitorSelect.value = String(msg.config.monitor);
          fpsSelect.value = String(msg.config.fps);
          qualityRange.value = String(msg.config.quality);
          qualityValue.textContent = `${msg.config.quality}%`;
          scaleSelect.value = String(msg.config.scale);
        }
      }
    } catch {
      // Ignore malformed JSON
    }
  }

  // --- Low-latency frame decoder (always keeps only the latest frame) ---
  function enqueueFrame(buffer) {
    if (buffer.byteLength <= 12) return;
    pendingFrame = buffer;
    if (!isDecoding) {
      processNextFrame();
    }
  }

  async function processNextFrame() {
    if (!pendingFrame) {
      isDecoding = false;
      return;
    }
    isDecoding = true;
    const buffer = pendingFrame;
    pendingFrame = null;

    try {
      const view = new DataView(buffer);
      const width = view.getUint32(0, true);
      const height = view.getUint32(4, true);
      const jpegBlob = new Blob([buffer.slice(12)], { type: "image/jpeg" });

      const bitmap = await createImageBitmap(jpegBlob);
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
        statRes.textContent = `${width}×${height}`;
      }
      ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      bitmap.close();
      framesInWindow++;
    } catch {
      // Drop corrupted frame silently
    }

    if (pendingFrame) {
      requestAnimationFrame(processNextFrame);
    } else {
      isDecoding = false;
    }
  }

  // --- Controls ---
  function sendConfig(partial) {
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({ type: "config", ...partial }));
    }
  }

  monitorSelect.addEventListener("change", () => {
    sendConfig({ monitor: Number(monitorSelect.value) });
  });

  fpsSelect.addEventListener("change", () => {
    sendConfig({ fps: Number(fpsSelect.value) });
  });

  scaleSelect.addEventListener("change", () => {
    sendConfig({ scale: Number(scaleSelect.value) });
  });

  qualityRange.addEventListener("input", () => {
    qualityValue.textContent = `${qualityRange.value}%`;
  });

  qualityRange.addEventListener("change", () => {
    sendConfig({ quality: Number(qualityRange.value) });
  });

  fitBtn.addEventListener("click", () => {
    const isFill = canvas.classList.toggle("fill-mode");
    fitBtn.textContent = isFill ? "Étirer" : "Ajuster";
  });

  fullscreenBtn.addEventListener("click", async () => {
    if (!document.fullscreenElement) {
      try {
        await viewerView.requestFullscreen();
      } catch {
        // Ignore if denied
      }
    } else {
      await document.exitFullscreen();
    }
  });

  document.addEventListener("fullscreenchange", () => {
    fullscreenBtn.textContent = document.fullscreenElement ? "Quitter" : "Plein écran";
  });

  disconnectBtn.addEventListener("click", () => {
    intentionalClose = true;
    clearTimeout(reconnectTimer);
    clearInterval(pingInterval);
    clearInterval(statsInterval);
    if (ws) {
      ws.close();
      ws = null;
    }
    releaseWakeLock();
    if (document.fullscreenElement) {
      document.exitFullscreen().catch(() => {});
    }
    viewerView.classList.add("hidden");
    connectView.classList.remove("hidden");
  });

  // --- Auto-hide HUD ---
  function showHud() {
    hud.classList.remove("hud-hidden");
    scheduleHudHide();
  }

  function scheduleHudHide() {
    clearTimeout(hudHideTimer);
    hudHideTimer = setTimeout(() => {
      if (!viewerView.classList.contains("hidden") && !hud.matches(":hover")) {
        hud.classList.add("hud-hidden");
      }
    }, 3000);
  }

  viewerView.addEventListener("mousemove", showHud);
  viewerView.addEventListener("touchstart", showHud, { passive: true });
  hud.addEventListener("mouseenter", () => clearTimeout(hudHideTimer));
  hud.addEventListener("mouseleave", scheduleHudHide);

  function showOverlay(msg) {
    overlayMessage.textContent = msg;
    overlayStatus.classList.remove("hidden");
  }

  function hideOverlay() {
    overlayStatus.classList.add("hidden");
  }

  // --- Screen Wake Lock ---
  async function requestWakeLock() {
    if ("wakeLock" in navigator) {
      try {
        wakeLock = await navigator.wakeLock.request("screen");
      } catch {
        // Not supported or denied (e.g. HTTP context)
      }
    }
  }

  function releaseWakeLock() {
    if (wakeLock) {
      wakeLock.release().catch(() => {});
      wakeLock = null;
    }
  }
})();
