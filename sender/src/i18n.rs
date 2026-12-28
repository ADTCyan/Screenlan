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
        // 1. User-saved preference
        if let Some(path) = Self::user_lang_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Some(lang) = Self::from_code(&content) {
                    return lang;
                }
            }
        }
        // 2. Installer-selected language next to executable (NSIS hook)
        if let Some(path) = Self::install_lang_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Some(lang) = Self::from_code(&content) {
                    return lang;
                }
            }
        }
        // 3. OS locale environment fallback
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
    pub test_mode_label: &'static str,
    pub test_mode_checkbox: &'static str,
    pub language_label: &'static str,
    pub vdisp_card_title: &'static str,
    pub active_badge: &'static str,
    pub inactive_badge: &'static str,
    pub pos_right: &'static str,
    pub pos_left: &'static str,
    pub remove_vdisp: &'static str,
    pub create_vdisp: &'static str,
    pub download_vdisp_driver: &'static str,
    pub activity_log_title: &'static str,
    pub update_downloading: &'static str,
    pub update_ready_prefix: &'static str,
    pub restart_now: &'static str,
}

static STRINGS_FR: Strings = Strings {
    app_title: "ScreenLAN — Émetteur",
    status_streaming: "EN DIFFUSION",
    status_stopped: "ARRÊTÉ",
    close_tooltip: "Fermer",
    minimize_tooltip: "Réduire",
    ready_log: "Prêt. Cliquez sur « Démarrer la diffusion ».",
    stopped_log: "Diffusion arrêtée.",
    invalid_port_err: "Port invalide (entrez un nombre entre 1 et 65535).",
    connection_card_title: "ADRESSE DE CONNEXION (PC RÉCEPTEUR)",
    copy_link: "Copier le lien",
    copy_ip: "Copier l'IP",
    link_copied: "Lien local copié !",
    ip_copied: "IP copiée !",
    direct_lan_label: "Lien direct LAN :",
    start_broadcast: "Démarrer la diffusion",
    stop_broadcast: "Arrêter la diffusion",
    settings_card_title: "PARAMÈTRES DE CAPTURE",
    refresh_btn: "Actualiser",
    monitor_label: "Écran à diffuser",
    no_monitor: "Aucun écran détecté",
    tcp_port_label: "Port TCP",
    fps_label: "Images / seconde",
    jpeg_quality_label: "Qualité JPEG",
    scale_label: "Échelle",
    test_mode_label: "Mode test",
    test_mode_checkbox: "Diffuser la mire animée (test réseau)",
    language_label: "Langue",
    vdisp_card_title: "ÉCRAN VIRTUEL SECONDAIRE",
    active_badge: "Actif",
    inactive_badge: "Inactif",
    pos_right: "À droite",
    pos_left: "À gauche",
    remove_vdisp: "Supprimer l'écran virtuel",
    create_vdisp: "Créer un écran virtuel",
    download_vdisp_driver: "Télécharger / configurer le pilote d'écran virtuel",
    activity_log_title: "JOURNAL D'ACTIVITÉ",
    update_downloading: "Téléchargement de la mise à jour en arrière-plan…",
    update_ready_prefix: "Mise à jour installée :",
    restart_now: "Redémarrer maintenant",
};

static STRINGS_EN: Strings = Strings {
    app_title: "ScreenLAN — Sender",
    status_streaming: "STREAMING",
    status_stopped: "STOPPED",
    close_tooltip: "Close",
    minimize_tooltip: "Minimize",
    ready_log: "Ready. Click \"Start Broadcasting\".",
    stopped_log: "Broadcast stopped.",
    invalid_port_err: "Invalid port (enter a number between 1 and 65535).",
    connection_card_title: "CONNECTION ADDRESS (RECEIVER DEVICE)",
    copy_link: "Copy Link",
    copy_ip: "Copy IP",
    link_copied: "Local link copied!",
    ip_copied: "IP copied!",
    direct_lan_label: "Direct LAN link:",
    start_broadcast: "Start Broadcasting",
    stop_broadcast: "Stop Broadcasting",
    settings_card_title: "CAPTURE SETTINGS",
    refresh_btn: "Refresh",
    monitor_label: "Monitor to share",
    no_monitor: "No monitor detected",
    tcp_port_label: "TCP Port",
    fps_label: "Frames / second",
    jpeg_quality_label: "JPEG Quality",
    scale_label: "Scale",
    test_mode_label: "Test mode",
    test_mode_checkbox: "Stream animated test pattern (network test)",
    language_label: "Language",
    vdisp_card_title: "VIRTUAL SECONDARY DISPLAY",
    active_badge: "Active",
    inactive_badge: "Inactive",
    pos_right: "Right",
    pos_left: "Left",
    remove_vdisp: "Remove virtual display",
    create_vdisp: "Create virtual display",
    download_vdisp_driver: "Download / configure Virtual Display Driver",
    activity_log_title: "ACTIVITY LOG",
    update_downloading: "Downloading update in the background…",
    update_ready_prefix: "Update installed:",
    restart_now: "Restart now",
};

static STRINGS_ES: Strings = Strings {
    app_title: "ScreenLAN — Emisor",
    status_streaming: "TRANSMITIENDO",
    status_stopped: "DETENIDO",
    close_tooltip: "Cerrar",
    minimize_tooltip: "Minimizar",
    ready_log: "Listo. Haz clic en « Iniciar transmisión ».",
    stopped_log: "Transmisión detenida.",
    invalid_port_err: "Puerto no válido (introduce un número entre 1 y 65535).",
    connection_card_title: "DIRECCIÓN DE CONEXIÓN (DISPOSITIVO RECEPTOR)",
    copy_link: "Copiar enlace",
    copy_ip: "Copiar IP",
    link_copied: "¡Enlace local copiado!",
    ip_copied: "¡IP copiada!",
    direct_lan_label: "Enlace LAN directo:",
    start_broadcast: "Iniciar transmisión",
    stop_broadcast: "Detener transmisión",
    settings_card_title: "CONFIGURACIÓN DE CAPTURA",
    refresh_btn: "Actualizar",
    monitor_label: "Pantalla a compartir",
    no_monitor: "Ninguna pantalla detectada",
    tcp_port_label: "Puerto TCP",
    fps_label: "Imágenes / segundo",
    jpeg_quality_label: "Calidad JPEG",
    scale_label: "Escala",
    test_mode_label: "Modo prueba",
    test_mode_checkbox: "Transmitir patrón animado (prueba de red)",
    language_label: "Idioma",
    vdisp_card_title: "PANTALLA VIRTUAL SECUNDARIA",
    active_badge: "Activa",
    inactive_badge: "Inactiva",
    pos_right: "Derecha",
    pos_left: "Izquierda",
    remove_vdisp: "Eliminar pantalla virtual",
    create_vdisp: "Crear pantalla virtual",
    download_vdisp_driver: "Descargar / configurar el controlador de pantalla virtual",
    activity_log_title: "REGISTRO DE ACTIVIDAD",
    update_downloading: "Descargando actualización en segundo plano…",
    update_ready_prefix: "Actualización instalada:",
    restart_now: "Reiniciar ahora",
};

static STRINGS_DE: Strings = Strings {
    app_title: "ScreenLAN — Sender",
    status_streaming: "ÜBERTRAGUNG",
    status_stopped: "GESTOPPT",
    close_tooltip: "Schließen",
    minimize_tooltip: "Minimieren",
    ready_log: "Bereit. Klicken Sie auf „Übertragung starten“.",
    stopped_log: "Übertragung gestoppt.",
    invalid_port_err: "Ungültiger Port (Zahl zwischen 1 und 65535 eingeben).",
    connection_card_title: "VERBINDUNGSADRESSE (EMPFÄNGERGERÄT)",
    copy_link: "Link kopieren",
    copy_ip: "IP kopieren",
    link_copied: "Lokaler Link kopiert!",
    ip_copied: "IP kopiert!",
    direct_lan_label: "Direkter LAN-Link:",
    start_broadcast: "Übertragung starten",
    stop_broadcast: "Übertragung stoppen",
    settings_card_title: "AUFNAHMEEINSTELLUNGEN",
    refresh_btn: "Aktualisieren",
    monitor_label: "Bildschirm",
    no_monitor: "Kein Bildschirm erkannt",
    tcp_port_label: "TCP-Port",
    fps_label: "Bilder / Sekunde",
    jpeg_quality_label: "JPEG-Qualität",
    scale_label: "Skalierung",
    test_mode_label: "Testmodus",
    test_mode_checkbox: "Animiertes Testbild senden (Netzwerktest)",
    language_label: "Sprache",
    vdisp_card_title: "VIRTUELLER ZWEITBILDSCHIRM",
    active_badge: "Aktiv",
    inactive_badge: "Inaktiv",
    pos_right: "Rechts",
    pos_left: "Links",
    remove_vdisp: "Virtuellen Bildschirm entfernen",
    create_vdisp: "Virtuellen Bildschirm erstellen",
    download_vdisp_driver: "Treiber für virtuellen Bildschirm herunterladen",
    activity_log_title: "AKTIVITÄTSPROTOKOLL",
    update_downloading: "Update wird im Hintergrund heruntergeladen…",
    update_ready_prefix: "Update installiert:",
    restart_now: "Jetzt neu starten",
};
