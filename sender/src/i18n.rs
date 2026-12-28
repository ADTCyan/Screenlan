use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    Es,
    De,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::Fr, Lang::En, Lang::Es, Lang::De];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::De => "de",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Fr => "FR",
            Lang::En => "EN",
            Lang::Es => "ES",
            Lang::De => "DE",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        let lower = s.trim().to_ascii_lowercase();
        if lower.starts_with("fr") {
            Some(Lang::Fr)
        } else if lower.starts_with("en") {
            Some(Lang::En)
        } else if lower.starts_with("es") {
            Some(Lang::Es)
        } else if lower.starts_with("de") {
            Some(Lang::De)
        } else {
            None
        }
    }

    fn user_lang_file() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("APPDATA")
                .map(|p| PathBuf::from(p).join("ScreenLAN").join("lang.txt"))
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var_os("HOME").map(|p| {
                PathBuf::from(p)
                    .join("Library")
                    .join("Application Support")
                    .join("ScreenLAN")
                    .join("lang.txt")
            })
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
                .map(|p| p.join("screenlan").join("lang.txt"))
        }
    }

    fn install_lang_file() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("lang.txt")))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::user_lang_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Some(lang) = Self::from_code(&content) {
                    return lang;
                }
            }
        }
        if let Some(path) = Self::install_lang_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Some(lang) = Self::from_code(&content) {
                    return lang;
                }
            }
        }
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(key) {
                if let Some(lang) = Self::from_code(&val) {
                    return lang;
                }
            }
        }
        Lang::En
    }

    pub fn save(self) {
        if let Some(path) = Self::user_lang_file() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, self.code());
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Fr => &STRINGS_FR,
            Lang::En => &STRINGS_EN,
            Lang::Es => &STRINGS_ES,
            Lang::De => &STRINGS_DE,
        }
    }
}

pub struct Strings {
    pub app_title: &'static str,
    pub status_streaming: &'static str,
    pub status_stopped: &'static str,
    pub close_tooltip: &'static str,
    pub minimize_tooltip: &'static str,
    pub ready_log: &'static str,
    pub stopped_log: &'static str,
    pub invalid_port_err: &'static str,
    pub connection_card_title: &'static str,
    pub copy_link: &'static str,
    pub copy_ip: &'static str,
    pub link_copied: &'static str,
    pub ip_copied: &'static str,
    pub direct_lan_label: &'static str,
    pub mdns_label: &'static str,
    pub qr_caption: &'static str,
    pub start_broadcast: &'static str,
    pub stop_broadcast: &'static str,
    pub settings_card_title: &'static str,
    pub refresh_btn: &'static str,
    pub monitor_label: &'static str,
    pub no_monitor: &'static str,
    pub tcp_port_label: &'static str,
    pub fps_label: &'static str,
    pub jpeg_quality_label: &'static str,
    pub scale_label: &'static str,
    pub adaptive_label: &'static str,
    pub adaptive_checkbox: &'static str,
    pub remote_input_label: &'static str,
    pub remote_input_checkbox: &'static str,
    pub audio_label: &'static str,
    pub audio_checkbox: &'static str,
    pub test_mode_label: &'static str,
    pub test_mode_checkbox: &'static str,
    pub startup_label: &'static str,
    pub login_autostart_checkbox: &'static str,
    pub auto_broadcast_checkbox: &'static str,
    pub minimize_tray_checkbox: &'static str,
    pub language_label: &'static str,
    pub vdisp_card_title: &'static str,
    pub active_badge: &'static str,
    pub inactive_badge: &'static str,
    pub pos_right: &'static str,
    pub pos_left: &'static str,
    pub remove_vdisp: &'static str,
    pub create_vdisp: &'static str,
    pub open_display_settings: &'static str,
    pub download_vdisp_driver: &'static str,
    pub vdisp_windows_hint_installed: &'static str,
    pub vdisp_windows_hint_missing: &'static str,
    pub activity_log_title: &'static str,
    pub tray_show: &'static str,
    pub tray_toggle: &'static str,
    pub tray_quit: &'static str,
    pub check_updates_btn: &'static str,
    pub checking_updates: &'static str,
    pub up_to_date: &'static str,
    pub update_downloading: &'static str,
    pub update_ready_prefix: &'static str,
    pub restart_now: &'static str,
}

static STRINGS_FR: Strings = Strings {
    app_title: "ScreenLAN — Émetteur",
    status_streaming: "EN DIFFUSION",
    status_stopped: "ARRÊTÉ",
    close_tooltip: "Fermer (ou réduire dans la barre des tâches)",
    minimize_tooltip: "Réduire",
    ready_log: "Prêt. Cliquez sur « Démarrer la diffusion ».",
    stopped_log: "Diffusion arrêtée.",
    invalid_port_err: "Port invalide (entrez un nombre entre 1 et 65535).",
    connection_card_title: "ADRESSE DE CONNEXION (PC / TABLETTE RÉCEPTEUR)",
    copy_link: "Copier le lien",
    copy_ip: "Copier l'IP",
    link_copied: "Lien local copié !",
    ip_copied: "IP copiée !",
    direct_lan_label: "Lien direct LAN :",
    mdns_label: "Lien fixe mDNS :",
    qr_caption: "Scanner sur mobile/tablette",
    start_broadcast: "Démarrer la diffusion",
    stop_broadcast: "Arrêter la diffusion",
    settings_card_title: "PARAMÈTRES DE CAPTURE & OPTIONS",
    refresh_btn: "Actualiser",
    monitor_label: "Écran à diffuser",
    no_monitor: "Aucun écran détecté",
    tcp_port_label: "Port TCP",
    fps_label: "Images / seconde",
    jpeg_quality_label: "Qualité JPEG",
    scale_label: "Échelle",
    adaptive_label: "Qualité auto",
    adaptive_checkbox: "Ajuster qualité/FPS selon la latence Wi-Fi",
    remote_input_label: "Contrôle distant",
    remote_input_checkbox: "Autoriser souris, tactile & clavier depuis le récepteur",
    audio_label: "Audio PC",
    audio_checkbox: "Diffuser le son du PC (WASAPI loopback)",
    test_mode_label: "Mode test",
    test_mode_checkbox: "Diffuser la mire animée (test réseau)",
    startup_label: "Démarrage",
    login_autostart_checkbox: "Lancer ScreenLAN au démarrage du PC",
    auto_broadcast_checkbox: "Démarrer la diffusion automatiquement",
    minimize_tray_checkbox: "Réduire dans la barre des tâches à la fermeture",
    language_label: "Langue",
    vdisp_card_title: "ÉCRAN VIRTUEL SECONDAIRE",
    active_badge: "Actif",
    inactive_badge: "Inactif",
    pos_right: "À droite",
    pos_left: "À gauche",
    remove_vdisp: "Supprimer l'écran virtuel",
    create_vdisp: "Activer l'écran virtuel",
    open_display_settings: "Paramètres d'affichage",
    download_vdisp_driver: "Télécharger Virtual Display Driver (GitHub)",
    vdisp_windows_hint_installed: "Pilote Virtual Display Driver détecté ! Étendez l'affichage dans Windows puis sélectionnez le 2e écran ci-dessus.",
    vdisp_windows_hint_missing: "Installez le pilote gratuit Virtual Display Driver pour ajouter un vrai second écran étendu sans câble HDMI.",
    activity_log_title: "JOURNAL D'ACTIVITÉ",
    tray_show: "Afficher ScreenLAN",
    tray_toggle: "Démarrer / Arrêter la diffusion",
    tray_quit: "Quitter",
    check_updates_btn: "Mises à jour",
    checking_updates: "Vérification des mises à jour…",
    up_to_date: "ScreenLAN est à jour",
    update_downloading: "Téléchargement de la mise à jour en arrière-plan…",
    update_ready_prefix: "Mise à jour installée :",
    restart_now: "Redémarrer maintenant",
};

static STRINGS_EN: Strings = Strings {
    app_title: "ScreenLAN — Sender",
    status_streaming: "STREAMING",
    status_stopped: "STOPPED",
    close_tooltip: "Close (or minimize to tray)",
    minimize_tooltip: "Minimize",
    ready_log: "Ready. Click \"Start Broadcasting\".",
    stopped_log: "Broadcast stopped.",
    invalid_port_err: "Invalid port (enter a number between 1 and 65535).",
    connection_card_title: "CONNECTION ADDRESS (RECEIVER PC / TABLET)",
    copy_link: "Copy Link",
    copy_ip: "Copy IP",
    link_copied: "Local link copied!",
    ip_copied: "IP copied!",
    direct_lan_label: "Direct LAN link:",
    mdns_label: "Fixed mDNS link:",
    qr_caption: "Scan on mobile/tablet",
    start_broadcast: "Start Broadcasting",
    stop_broadcast: "Stop Broadcasting",
    settings_card_title: "CAPTURE SETTINGS & OPTIONS",
    refresh_btn: "Refresh",
    monitor_label: "Monitor to share",
    no_monitor: "No monitor detected",
    tcp_port_label: "TCP Port",
    fps_label: "Frames / second",
    jpeg_quality_label: "JPEG Quality",
    scale_label: "Scale",
    adaptive_label: "Auto quality",
    adaptive_checkbox: "Adapt quality/FPS to Wi-Fi latency (ABR)",
    remote_input_label: "Remote control",
    remote_input_checkbox: "Allow mouse, touch & keyboard from receiver",
    audio_label: "System audio",
    audio_checkbox: "Stream PC audio (WASAPI loopback)",
    test_mode_label: "Test mode",
    test_mode_checkbox: "Stream animated test pattern (network test)",
    startup_label: "Startup",
    login_autostart_checkbox: "Launch ScreenLAN on OS login",
    auto_broadcast_checkbox: "Start broadcasting automatically",
    minimize_tray_checkbox: "Minimize to system tray on close",
    language_label: "Language",
    vdisp_card_title: "VIRTUAL SECONDARY DISPLAY",
    active_badge: "Active",
    inactive_badge: "Inactive",
    pos_right: "Right",
    pos_left: "Left",
    remove_vdisp: "Remove virtual display",
    create_vdisp: "Enable virtual display",
    open_display_settings: "Display Settings",
    download_vdisp_driver: "Download Virtual Display Driver (GitHub)",
    vdisp_windows_hint_installed: "Virtual Display Driver detected! Set Displays to Extend in Windows and pick the virtual monitor above.",
    vdisp_windows_hint_missing: "Install the free Virtual Display Driver to create a real extended monitor without an HDMI dummy plug.",
    activity_log_title: "ACTIVITY LOG",
    tray_show: "Show ScreenLAN",
    tray_toggle: "Start / Stop Broadcast",
    tray_quit: "Quit",
    check_updates_btn: "Updates",
    checking_updates: "Checking for updates…",
    up_to_date: "ScreenLAN is up to date",
    update_downloading: "Downloading update in the background…",
    update_ready_prefix: "Update installed:",
    restart_now: "Restart now",
};

static STRINGS_ES: Strings = Strings {
    app_title: "ScreenLAN — Emisor",
    status_streaming: "TRANSMITIENDO",
    status_stopped: "DETENIDO",
    close_tooltip: "Cerrar (o minimizar a la bandeja)",
    minimize_tooltip: "Minimizar",
    ready_log: "Listo. Haz clic en « Iniciar transmisión ».",
    stopped_log: "Transmisión detenida.",
    invalid_port_err: "Puerto no válido (introduce un número entre 1 y 65535).",
    connection_card_title: "DIRECCIÓN DE CONEXIÓN (RECEPTOR PC / TABLET)",
    copy_link: "Copiar enlace",
    copy_ip: "Copiar IP",
    link_copied: "¡Enlace local copiado!",
    ip_copied: "¡IP copiada!",
    direct_lan_label: "Enlace LAN directo:",
    mdns_label: "Enlace fijo mDNS:",
    qr_caption: "Escanear en móvil/tablet",
    start_broadcast: "Iniciar transmisión",
    stop_broadcast: "Detener transmisión",
    settings_card_title: "CONFIGURACIÓN DE CAPTURA Y OPCIONES",
    refresh_btn: "Actualizar",
    monitor_label: "Pantalla a compartir",
    no_monitor: "Ninguna pantalla detectada",
    tcp_port_label: "Puerto TCP",
    fps_label: "Imágenes / segundo",
    jpeg_quality_label: "Calidad JPEG",
    scale_label: "Escala",
    adaptive_label: "Calidad auto",
    adaptive_checkbox: "Ajustar calidad/FPS según latencia Wi-Fi",
    remote_input_label: "Control remoto",
    remote_input_checkbox: "Permitir ratón, táctil y teclado desde el receptor",
    audio_label: "Audio PC",
    audio_checkbox: "Transmitir audio del PC (WASAPI loopback)",
    test_mode_label: "Modo prueba",
    test_mode_checkbox: "Transmitir patrón animado (prueba de red)",
    startup_label: "Inicio",
    login_autostart_checkbox: "Abrir ScreenLAN al iniciar sesión",
    auto_broadcast_checkbox: "Iniciar transmisión automáticamente",
    minimize_tray_checkbox: "Minimizar a la bandeja al cerrar",
    language_label: "Idioma",
    vdisp_card_title: "PANTALLA VIRTUAL SECUNDARIA",
    active_badge: "Activa",
    inactive_badge: "Inactiva",
    pos_right: "Derecha",
    pos_left: "Izquierda",
    remove_vdisp: "Eliminar pantalla virtual",
    create_vdisp: "Activar pantalla virtual",
    open_display_settings: "Configuración de pantalla",
    download_vdisp_driver: "Descargar Virtual Display Driver (GitHub)",
    vdisp_windows_hint_installed: "¡Virtual Display Driver detectado! Extiende las pantallas en Windows y elige el monitor virtual arriba.",
    vdisp_windows_hint_missing: "Instala gratis Virtual Display Driver para crear un segundo monitor extendido sin conector HDMI.",
    activity_log_title: "REGISTRO DE ACTIVIDAD",
    tray_show: "Mostrar ScreenLAN",
    tray_toggle: "Iniciar / Detener transmisión",
    tray_quit: "Salir",
    check_updates_btn: "Actualizar",
    checking_updates: "Buscando actualizaciones…",
    up_to_date: "ScreenLAN está actualizado",
    update_downloading: "Descargando actualización en segundo plano…",
    update_ready_prefix: "Actualización instalada:",
    restart_now: "Reiniciar ahora",
};

static STRINGS_DE: Strings = Strings {
    app_title: "ScreenLAN — Sender",
    status_streaming: "ÜBERTRAGUNG",
    status_stopped: "GESTOPPT",
    close_tooltip: "Schließen (oder in den Infobereich minimieren)",
    minimize_tooltip: "Minimieren",
    ready_log: "Bereit. Klicken Sie auf „Übertragung starten“.",
    stopped_log: "Übertragung gestoppt.",
    invalid_port_err: "Ungültiger Port (Zahl zwischen 1 und 65535 eingeben).",
    connection_card_title: "VERBINDUNGSADRESSE (EMPFÄNGER PC / TABLET)",
    copy_link: "Link kopieren",
    copy_ip: "IP kopieren",
    link_copied: "Lokaler Link kopiert!",
    ip_copied: "IP kopiert!",
    direct_lan_label: "Direkter LAN-Link:",
    mdns_label: "Fester mDNS-Link:",
    qr_caption: "Mit Handy/Tablet scannen",
    start_broadcast: "Übertragung starten",
    stop_broadcast: "Übertragung stoppen",
    settings_card_title: "AUFNAHMEEINSTELLUNGEN & OPTIONEN",
    refresh_btn: "Aktualisieren",
    monitor_label: "Bildschirm",
    no_monitor: "Kein Bildschirm erkannt",
    tcp_port_label: "TCP-Port",
    fps_label: "Bilder / Sekunde",
    jpeg_quality_label: "JPEG-Qualität",
    scale_label: "Skalierung",
    adaptive_label: "Auto-Qualität",
    adaptive_checkbox: "Qualität/FPS an WLAN-Latenz anpassen (ABR)",
    remote_input_label: "Fernsteuerung",
    remote_input_checkbox: "Maus, Touch & Tastatur vom Empfänger erlauben",
    audio_label: "PC-Audio",
    audio_checkbox: "PC-Ton übertragen (WASAPI Loopback)",
    test_mode_label: "Testmodus",
    test_mode_checkbox: "Animiertes Testbild senden (Netzwerktest)",
    startup_label: "Autostart",
    login_autostart_checkbox: "ScreenLAN beim Systemstart starten",
    auto_broadcast_checkbox: "Übertragung automatisch starten",
    minimize_tray_checkbox: "Beim Schließen in den Infobereich minimieren",
    language_label: "Sprache",
    vdisp_card_title: "VIRTUELLER ZWEITBILDSCHIRM",
    active_badge: "Aktiv",
    inactive_badge: "Inaktiv",
    pos_right: "Rechts",
    pos_left: "Links",
    remove_vdisp: "Virtuellen Bildschirm entfernen",
    create_vdisp: "Virtuellen Bildschirm aktivieren",
    open_display_settings: "Anzeigeeinstellungen",
    download_vdisp_driver: "Virtual Display Driver herunterladen (GitHub)",
    vdisp_windows_hint_installed: "Virtual Display Driver erkannt! Anzeige in Windows erweitern und oben den 2. Bildschirm wählen.",
    vdisp_windows_hint_missing: "Installieren Sie den kostenlosen Virtual Display Driver für einen echten erweiterten Zweitbildschirm.",
    activity_log_title: "AKTIVITÄTSPROTOKOLL",
    tray_show: "ScreenLAN anzeigen",
    tray_toggle: "Übertragung starten / stoppen",
    tray_quit: "Beenden",
    check_updates_btn: "Updates",
    checking_updates: "Suche nach Updates…",
    up_to_date: "ScreenLAN ist aktuell",
    update_downloading: "Update wird im Hintergrund heruntergeladen…",
    update_ready_prefix: "Update installiert:",
    restart_now: "Jetzt neu starten",
};
