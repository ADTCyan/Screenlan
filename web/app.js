(() => {
  const STORAGE_KEY = "screenlan_recent_hosts";
  const LANG_STORAGE_KEY = "screenlan_web_lang";

  const I18N = {
    fr: {
      subtitle: "Transformez cet appareil en écran supplémentaire via LAN",
      httpsTitle: "Page ouverte en HTTPS :",
      httpsBody: "les navigateurs bloquent les connexions ws:// vers une IP locale.",
      openHttp: "Ouvrir en HTTP",
      hostLabel: "IP locale du PC émetteur ou screenlan.local",
      portLabel: "Port",
      connectBtn: "Se connecter à l'écran",
      recentLabel: "Connexions récentes :",
      helpTitle: "Comment démarrer :",
      helpStep1: "Lancez ScreenLAN sur le PC émetteur puis cliquez sur Démarrer la diffusion.",
      helpStep2: "Ouvrez le lien local affiché (http://<IP>:9876/) ou scannez le QR code.",
      helpStep3: "Cliquez sur Plein écran pour utiliser cet appareil comme écran secondaire.",
      hudMonitor: "Écran",
      hudScale: "Échelle",
      hudQuality: "Qualité",
      fitContain: "Ajuster",
      fitFill: "Étirer",
      fullscreen: "Plein écran",
      exitFullscreen: "Quitter",
      disconnect: "Déconnecter",
      audioOn: "Audio : ON",
      audioOff: "Audio : OFF",
      controlOn: "Contrôle : ON",
      controlOff: "Contrôle : OFF",
      invalidHost: "Veuillez saisir une adresse IP locale valide.",
      connecting: (ep) => `Connexion à ${ep}…`,
      retrying: (ep) => `Tentative de connexion à ${ep}…`,
      reconnecting: (ep) => `Connexion interrompue — reconnexion à ${ep}…`,
      connectFailed: (host, port) =>
        `Impossible de joindre ${host}:${port}. Vérifiez que « Démarrer la diffusion » est actif sur le PC émetteur et que les deux appareils sont sur le même réseau local.`,
    },
    en: {
      subtitle: "Turn this device into a secondary display over LAN",
      httpsTitle: "HTTPS page detected:",
      httpsBody: "browsers block direct ws:// connections to local IPs.",
      openHttp: "Open in HTTP",
      hostLabel: "Host PC local IP or screenlan.local",
      portLabel: "Port",
      connectBtn: "Connect to Display",
      recentLabel: "Recent connections:",
      helpTitle: "How to start:",
      helpStep1: "Launch ScreenLAN on the host PC and click Start Broadcasting.",
      helpStep2: "Open the displayed local link (http://<IP>:9876/) or scan the QR code.",
      helpStep3: "Click Fullscreen to use this device as a secondary display.",
      hudMonitor: "Monitor",
      hudScale: "Scale",
      hudQuality: "Quality",
      fitContain: "Fit",
      fitFill: "Fill",
      fullscreen: "Fullscreen",
      exitFullscreen: "Exit",
      disconnect: "Disconnect",
      audioOn: "Audio: ON",
      audioOff: "Audio: OFF",
      controlOn: "Control: ON",
      controlOff: "Control: OFF",
      invalidHost: "Please enter a valid local IP address.",
      connecting: (ep) => `Connecting to ${ep}…`,
      retrying: (ep) => `Attempting to connect to ${ep}…`,
      reconnecting: (ep) => `Connection interrupted — reconnecting to ${ep}…`,
      connectFailed: (host, port) =>
        `Unable to reach ${host}:${port}. Make sure Broadcasting is started on the host PC and both devices are on the same local network.`,
    },
    es: {
      subtitle: "Convierte este dispositivo en una pantalla secundaria por LAN",
      httpsTitle: "Página HTTPS detectada:",
      httpsBody: "los navegadores bloquean conexiones ws:// a IPs locales.",
      openHttp: "Abrir en HTTP",
      hostLabel: "IP local del PC emisor o screenlan.local",
      portLabel: "Puerto",
      connectBtn: "Conectar a la pantalla",
      recentLabel: "Conexiones recientes:",
      helpTitle: "Cómo empezar:",
      helpStep1: "Abre ScreenLAN en el PC emisor y haz clic en Iniciar transmisión.",
      helpStep2: "Abre el enlace local mostrado (http://<IP>:9876/) o escanea el código QR.",
      helpStep3: "Haz clic en Pantalla completa para usar este dispositivo como monitor secundario.",
      hudMonitor: "Pantalla",
      hudScale: "Escala",
      hudQuality: "Calidad",
      fitContain: "Ajustar",
      fitFill: "Llenar",
      fullscreen: "Pantalla completa",
      exitFullscreen: "Salir",
      disconnect: "Desconectar",
      audioOn: "Audio: ON",
      audioOff: "Audio: OFF",
      controlOn: "Control: ON",
      controlOff: "Control: OFF",
      invalidHost: "Introduce una dirección IP local válida.",
      connecting: (ep) => `Conectando a ${ep}…`,
      retrying: (ep) => `Intentando conectar a ${ep}…`,
      reconnecting: (ep) => `Conexión interrumpida — reconectando a ${ep}…`,
      connectFailed: (host, port) =>
        `No se puede conectar con ${host}:${port}. Comprueba que la transmisión esté activa en el PC emisor y que ambos dispositivos estén en la misma red local.`,
    },
    de: {
      subtitle: "Verwandeln Sie dieses Gerät über LAN in einen Zweitbildschirm",
      httpsTitle: "HTTPS-Seite erkannt:",
      httpsBody: "Browser blockieren direkte ws://-Verbindungen zu lokalen IPs.",
      openHttp: "In HTTP öffnen",
      hostLabel: "Lokale IP des Host-PCs oder screenlan.local",
      portLabel: "Port",
      connectBtn: "Mit Bildschirm verbinden",
      recentLabel: "Letzte Verbindungen:",
      helpTitle: "So starten Sie:",
      helpStep1: "Starten Sie ScreenLAN auf dem Host-PC und klicken Sie auf Übertragung starten.",
      helpStep2: "Öffnen Sie den lokalen Link (http://<IP>:9876/) oder scannen Sie den QR-Code.",
      helpStep3: "Klicken Sie auf Vollbild, um dieses Gerät als Zweitbildschirm zu nutzen.",
      hudMonitor: "Bildschirm",
      hudScale: "Skalierung",
      hudQuality: "Qualität",
      fitContain: "Anpassen",
      fitFill: "Füllen",
      fullscreen: "Vollbild",
      exitFullscreen: "Beenden",
      disconnect: "Trennen",
      audioOn: "Audio: AN",
      audioOff: "Audio: AUS",
      controlOn: "Steuerung: AN",
      controlOff: "Steuerung: AUS",
      invalidHost: "Bitte geben Sie eine gültige lokale IP-Adresse ein.",
      connecting: (ep) => `Verbinde mit ${ep}…`,
      retrying: (ep) => `Verbindungsversuch zu ${ep}…`,
      reconnecting: (ep) => `Verbindung unterbrochen — verbinde erneut mit ${ep}…`,
      connectFailed: (host, port) =>
        `${host}:${port} nicht erreichbar. Stellen Sie sicher, dass die Übertragung aktiv ist und beide Geräte im selben LAN sind.`,
    },
  };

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
  const langSelect = document.getElementById("lang-select");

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
  const rotateBtn = document.getElementById("rotate-btn");
  const audioBtn = document.getElementById("audio-btn");
  const controlBtn = document.getElementById("control-btn");
  const fitBtn = document.getElementById("fit-btn");
  const fullscreenBtn = document.getElementById("fullscreen-btn");
  const disconnectBtn = document.getElementById("disconnect-btn");

  const canvas = document.getElementById("screen-canvas");
  const ctx = canvas.getContext("2d", { alpha: false, desynchronized: true });
  const overlayStatus = document.getElementById("overlay-status");
  const overlayMessage = document.getElementById("overlay-message");

  // --- Language handling ---
  function detectInitialLang() {
    const saved = localStorage.getItem(LANG_STORAGE_KEY);
    if (saved && I18N[saved]) return saved;
    const nav = (navigator.language || "en").slice(0, 2).toLowerCase();
    return I18N[nav] ? nav : "en";
  }

  let currentLang = detectInitialLang();
  function tr() {
    return I18N[currentLang] || I18N.en;
  }

  function applyTranslations() {
    const t = tr();
    document.documentElement.lang = currentLang;
    langSelect.value = currentLang;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (typeof t[key] === "string") {
        el.textContent = t[key];
      }
    });
    updateDynamicButtons();
  }

  langSelect.addEventListener("change", () => {
    currentLang = langSelect.value;
    localStorage.setItem(LANG_STORAGE_KEY, currentLang);
    applyTranslations();
  });

  // --- Connection & Streaming State ---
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

  // Frame decoding queue (full frames drop older ones, delta tiles apply sequentially)
  let frameQueue = [];
  let isDecoding = false;
  let framesInWindow = 0;
  let bytesInWindow = 0;
  let lastRttMs = null;

  // Rotation, Audio & Remote Input state
  let rotationDeg = 0;
  let audioMuted = true;
  let audioCtx = null;
  let nextAudioTime = 0;
  let serverAllowsInput = false;
  let remoteControlActive = true;
  let lastMoveSentAt = 0;

  function updateDynamicButtons() {
    const t = tr();
    fitBtn.textContent = canvas.classList.contains("fill-mode") ? t.fitFill : t.fitContain;
    fullscreenBtn.textContent = document.fullscreenElement ? t.exitFullscreen : t.fullscreen;
    audioBtn.textContent = audioMuted ? t.audioOff : t.audioOn;
    audioBtn.classList.toggle("btn-active", !audioMuted);
    controlBtn.classList.toggle("hidden", !serverAllowsInput);
    controlBtn.textContent = remoteControlActive ? t.controlOn : t.controlOff;
    controlBtn.classList.toggle("btn-active", serverAllowsInput && remoteControlActive);
    canvas.classList.toggle("remote-control-active", serverAllowsInput && remoteControlActive);
    rotateBtn.textContent = `${rotationDeg}°`;
  }

  applyTranslations();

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

  const urlParams = new URLSearchParams(window.location.search);
  const isLocalSenderHost =
    window.location.hostname &&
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
    let rawHost = hostInput.value
      .trim()
      .replace(/^https?:\/\//, "")
      .replace(/^wss?:\/\//, "")
      .replace(/\/.*$/, "");
    let port = Number(portInput.value) || 9876;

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
      showConnectError(tr().invalidHost);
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
      showConnectError(`${err.message} — http://${host}:${port}/`);
      return;
    }

    ws.binaryType = "arraybuffer";

    connectView.classList.add("hidden");
    viewerView.classList.remove("hidden");
    showOverlay(tr().connecting(`${host}:${port}`));
    statusDot.classList.add("reconnecting");

    ws.onopen = () => {
      hasConnectedOnce = true;
      failedAttempts = 0;
      frameQueue = [];
      saveRecent(host, port);
      hideOverlay();
      statusDot.classList.remove("reconnecting");
      requestWakeLock();
      scheduleHudHide();

      clearInterval(pingInterval);
      pingInterval = setInterval(() => {
        if (ws && ws.readyState === WebSocket.OPEN) {
          const payload = { type: "ping", t: Date.now() };
          if (lastRttMs !== null) payload.rtt = lastRttMs;
          ws.send(JSON.stringify(payload));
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
        handleBinaryPacket(event.data);
      }
    };

    ws.onerror = () => {};

    ws.onclose = () => {
      clearInterval(pingInterval);
      clearInterval(statsInterval);
      if (intentionalClose) return;

      if (!hasConnectedOnce) {
        failedAttempts += 1;
        if (failedAttempts >= 2) {
          viewerView.classList.add("hidden");
          connectView.classList.remove("hidden");
          showConnectError(tr().connectFailed(host, port));
          return;
        }
        statusDot.classList.add("reconnecting");
        showOverlay(tr().retrying(`${host}:${port}`));
      } else {
        statusDot.classList.add("reconnecting");
        showOverlay(tr().reconnecting(`${host}:${port}`));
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
        // Sync language with sender if user hasn't manually overridden it
        if (msg.lang && I18N[msg.lang] && !localStorage.getItem(LANG_STORAGE_KEY)) {
          currentLang = msg.lang;
          applyTranslations();
        }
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
          serverAllowsInput = Boolean(msg.config.allow_remote_input);
          updateDynamicButtons();
        }
      }
    } catch {
      // Ignore malformed JSON
    }
  }

  // --- Binary Packet Router: Audio ("SLA1"), Delta Tile ("SLT1"), Full Frame ---
  function handleBinaryPacket(buffer) {
    if (buffer.byteLength < 12) return;
    const bytes = new Uint8Array(buffer, 0, 4);

    // Audio PCM packet: b"SLA1"
    if (bytes[0] === 0x53 && bytes[1] === 0x4c && bytes[2] === 0x41 && bytes[3] === 0x31) {
      handleAudioPacket(buffer);
      return;
    }

    // Delta tile packet: b"SLT1"
    const isTile =
      bytes[0] === 0x53 && bytes[1] === 0x4c && bytes[2] === 0x54 && bytes[3] === 0x31;

    if (!isTile) {
      // Full frame supersedes any queued older frames/tiles
      frameQueue = [{ isTile: false, buffer }];
    } else {
      // Cap tile queue to prevent latency buildup
      if (frameQueue.length > 6) {
        frameQueue.shift();
      }
      frameQueue.push({ isTile: true, buffer });
    }

    if (!isDecoding) {
      processFrameQueue();
    }
  }

  async function processFrameQueue() {
    if (frameQueue.length === 0) {
      isDecoding = false;
      return;
    }
    isDecoding = true;
    const item = frameQueue.shift();

    try {
      const view = new DataView(item.buffer);
      if (item.isTile && item.buffer.byteLength > 28) {
        const fullW = view.getUint32(4, true);
        const fullH = view.getUint32(8, true);
        const x = view.getUint32(12, true);
        const y = view.getUint32(16, true);
        const tileW = view.getUint32(20, true);
        const tileH = view.getUint32(24, true);
        const jpegBlob = new Blob([item.buffer.slice(28)], { type: "image/jpeg" });
        const bitmap = await createImageBitmap(jpegBlob);
        if (canvas.width !== fullW || canvas.height !== fullH) {
          canvas.width = fullW;
          canvas.height = fullH;
          statRes.textContent = `${fullW}×${fullH}`;
        }
        ctx.drawImage(bitmap, x, y, tileW, tileH);
        bitmap.close();
        framesInWindow++;
      } else if (!item.isTile && item.buffer.byteLength > 12) {
        const width = view.getUint32(0, true);
        const height = view.getUint32(4, true);
        const jpegBlob = new Blob([item.buffer.slice(12)], { type: "image/jpeg" });
        const bitmap = await createImageBitmap(jpegBlob);
        if (canvas.width !== width || canvas.height !== height) {
          canvas.width = width;
          canvas.height = height;
          statRes.textContent = `${width}×${height}`;
        }
        ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
        bitmap.close();
        framesInWindow++;
      }
    } catch {
      // Drop corrupted frame silently
    }

    if (frameQueue.length > 0) {
      requestAnimationFrame(processFrameQueue);
    } else {
      isDecoding = false;
    }
  }

  // --- Web Audio API Playback (WASAPI loopback PCM-16 packets) ---
  function handleAudioPacket(buffer) {
    if (audioMuted || !audioCtx || buffer.byteLength <= 10) return;
    const view = new DataView(buffer);
    const sampleRate = view.getUint32(4, true);
    const channels = Math.max(1, Math.min(2, view.getUint16(8, true)));
    const pcmBytes = buffer.byteLength - 10;
    const totalSamples = Math.floor(pcmBytes / 2);
    const frameCount = Math.floor(totalSamples / channels);
    if (frameCount === 0 || sampleRate < 8000 || sampleRate > 192000) return;

    const pcm = new Int16Array(buffer, 10, frameCount * channels);
    const audioBuf = audioCtx.createBuffer(channels, frameCount, sampleRate);
    for (let c = 0; c < channels; c++) {
      const chData = audioBuf.getChannelData(c);
      for (let i = 0; i < frameCount; i++) {
        chData[i] = pcm[i * channels + c] / 32768.0;
      }
    }

    const src = audioCtx.createBufferSource();
    src.buffer = audioBuf;
    src.connect(audioCtx.destination);

    const now = audioCtx.currentTime;
    if (nextAudioTime < now || nextAudioTime > now + 0.25) {
      nextAudioTime = now + 0.04;
    }
    src.start(nextAudioTime);
    nextAudioTime += audioBuf.duration;
  }

  audioBtn.addEventListener("click", async () => {
    audioMuted = !audioMuted;
    if (!audioMuted) {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!audioCtx && AudioCtx) {
        audioCtx = new AudioCtx();
      }
      if (audioCtx && audioCtx.state === "suspended") {
        await audioCtx.resume().catch(() => {});
      }
      nextAudioTime = 0;
    }
    updateDynamicButtons();
  });

  // --- Screen Rotation (0 / 90 / 180 / 270 deg) ---
  rotateBtn.addEventListener("click", () => {
    canvas.classList.remove("rot-90", "rot-180", "rot-270");
    rotationDeg = (rotationDeg + 90) % 360;
    if (rotationDeg === 90) canvas.classList.add("rot-90");
    else if (rotationDeg === 180) canvas.classList.add("rot-180");
    else if (rotationDeg === 270) canvas.classList.add("rot-270");
    updateDynamicButtons();
  });

  // --- Remote Mouse / Touch / Wheel / Keyboard Input ---
  controlBtn.addEventListener("click", () => {
    remoteControlActive = !remoteControlActive;
    updateDynamicButtons();
  });

  function canSendInput() {
    return serverAllowsInput && remoteControlActive && ws && ws.readyState === WebSocket.OPEN;
  }

  function clientToNormalized(clientX, clientY) {
    const rect = canvas.getBoundingClientRect();
    if (!rect.width || !rect.height || !canvas.width || !canvas.height) return null;

    // Map screen coordinates to visual [0..1] box inside rotated bounding rect
    let vx = (clientX - rect.left) / rect.width;
    let vy = (clientY - rect.top) / rect.height;

    // Undo CSS rotation
    let u = vx;
    let v = vy;
    if (rotationDeg === 90) {
      u = vy;
      v = 1 - vx;
    } else if (rotationDeg === 180) {
      u = 1 - vx;
      v = 1 - vy;
    } else if (rotationDeg === 270) {
      u = 1 - vy;
      v = vx;
    }

    // Account for object-fit: contain letterboxing when not in fill-mode
    if (!canvas.classList.contains("fill-mode")) {
      const boxW = rotationDeg % 180 === 0 ? rect.width : rect.height;
      const boxH = rotationDeg % 180 === 0 ? rect.height : rect.width;
      const canvasRatio = canvas.width / canvas.height;
      const boxRatio = boxW / boxH;
      if (boxRatio > canvasRatio) {
        const renderedW = boxH * canvasRatio;
        const padX = (boxW - renderedW) / 2 / boxW;
        u = (u - padX) / (1 - 2 * padX);
      } else {
        const renderedH = boxW / canvasRatio;
        const padY = (boxH - renderedH) / 2 / boxH;
        v = (v - padY) / (1 - 2 * padY);
      }
    }

    if (u < 0 || u > 1 || v < 0 || v > 1) return null;
    return { x: u, y: v };
  }

  function sendInput(payload) {
    if (canSendInput()) {
      ws.send(JSON.stringify({ type: "input", ...payload }));
    }
  }

  canvas.addEventListener("pointermove", (e) => {
    if (!canSendInput()) return;
    const now = performance.now();
    if (now - lastMoveSentAt < 16) return;
    lastMoveSentAt = now;
    const pt = clientToNormalized(e.clientX, e.clientY);
    if (pt) sendInput({ action: "move", x: pt.x, y: pt.y });
  });

  canvas.addEventListener("pointerdown", (e) => {
    if (!canSendInput()) return;
    canvas.focus();
    const pt = clientToNormalized(e.clientX, e.clientY);
    if (pt) {
      sendInput({ action: "down", x: pt.x, y: pt.y, button: e.button });
    }
  });

  canvas.addEventListener("pointerup", (e) => {
    if (!canSendInput()) return;
    const pt = clientToNormalized(e.clientX, e.clientY);
    if (pt) {
      sendInput({ action: "up", x: pt.x, y: pt.y, button: e.button });
    }
  });

  canvas.addEventListener("contextmenu", (e) => {
    if (canSendInput()) e.preventDefault();
  });

  canvas.addEventListener(
    "wheel",
    (e) => {
      if (!canSendInput()) return;
      e.preventDefault();
      sendInput({
        action: "wheel",
        dx: e.deltaX / 100,
        dy: e.deltaY / 100,
      });
    },
    { passive: false }
  );

  canvas.addEventListener("keydown", (e) => {
    if (!canSendInput()) return;
    e.preventDefault();
    sendInput({ action: "key", key: e.key, down: true });
  });

  canvas.addEventListener("keyup", (e) => {
    if (!canSendInput()) return;
    e.preventDefault();
    sendInput({ action: "key", key: e.key, down: false });
  });

  // --- Keyboard Shortcuts (F: Fullscreen, R: Rotate, M: Audio Mute, C: Remote Control) ---
  window.addEventListener("keydown", (e) => {
    if (viewerView.classList.contains("hidden")) return;
    if (e.target && (e.target.tagName === "INPUT" || e.target.tagName === "SELECT")) return;
    const remoteCapturing = canSendInput() && document.activeElement === canvas;
    if (remoteCapturing && !e.altKey) return;

    const k = e.key.toLowerCase();
    if (k === "f") {
      e.preventDefault();
      fullscreenBtn.click();
    } else if (k === "r") {
      e.preventDefault();
      rotateBtn.click();
    } else if (k === "m") {
      e.preventDefault();
      audioBtn.click();
    } else if (k === "c" && serverAllowsInput) {
      e.preventDefault();
      controlBtn.click();
    }
  });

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
    canvas.classList.toggle("fill-mode");
    updateDynamicButtons();
  });

  fullscreenBtn.addEventListener("click", async () => {
    if (!document.fullscreenElement) {
      try {
        await viewerView.requestFullscreen();
      } catch {}
    } else {
      await document.exitFullscreen();
    }
  });

  document.addEventListener("fullscreenchange", updateDynamicButtons);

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
      } catch {}
    }
  }

  function releaseWakeLock() {
    if (wakeLock) {
      wakeLock.release().catch(() => {});
      wakeLock = null;
    }
  }
})();
