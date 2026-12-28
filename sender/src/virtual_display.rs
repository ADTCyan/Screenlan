use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualDisplayPosition {
    RightOfPrimary,
    LeftOfPrimary,
}

#[derive(Debug, Clone)]
pub struct VirtualDisplayStatus {
    pub active: bool,
    pub output_name: Option<String>,
    #[allow(dead_code)]
    pub driver_hint: String,
    pub driver_url: Option<&'static str>,
}

/// Inspects the OS to see if a virtual secondary display is active or supported.
pub fn detect_status() -> VirtualDisplayStatus {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("SOMMELIER_VERSION").is_some() {
            return VirtualDisplayStatus {
                active: false,
                output_name: None,
                driver_hint: "Environnement Linux ChromeOS (Crostini) détecté : le conteneur Linux ne peut pas créer un second moniteur matériel sur ChromeOS, mais peut diffuser l'écran Linux existant.".to_string(),
                driver_url: None,
            };
        }

        let xrandr = Command::new("xrandr").output();
        if let Ok(out) = xrandr {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if (line.starts_with("VIRTUAL") || line.starts_with("DVI-I-"))
                    && line.contains(" connected ")
                {
                    let name = line.split_whitespace().next().unwrap_or("VIRTUAL1").to_string();
                    return VirtualDisplayStatus {
                        active: true,
                        output_name: Some(name),
                        driver_hint: "Écran virtuel X11 actif via xrandr.".to_string(),
                        driver_url: None,
                    };
                }
            }
            if text.contains("VIRTUAL") || text.contains(" disconnected") {
                return VirtualDisplayStatus {
                    active: false,
                    output_name: None,
                    driver_hint: "Sortie virtuelle X11 disponible via xrandr.".to_string(),
                    driver_url: None,
                };
            }
        }

        VirtualDisplayStatus {
            active: false,
            output_name: None,
            driver_hint: "Sous Linux, installez un pilote virtuel (xserver-xorg-video-dummy ou EVDI) pour ajouter une sortie VIRTUAL1 reconnue comme écran secondaire.".to_string(),
            driver_url: Some("https://github.com/DisplayLink/evdi"),
        }
    }

    #[cfg(target_os = "windows")]
    {
        let installed = std::path::Path::new(r"C:\VirtualDisplayDriver").exists()
            || Command::new("pnputil")
                .args(["/enum-devices", "/class", "Display"])
                .output()
                .map(|o| {
                    let s = String::from_utf8_lossy(&o.stdout).to_lowercase();
                    s.contains("virtual display") || s.contains("mttvdd") || s.contains("iddsample")
                })
                .unwrap_or(false);

        if installed {
            VirtualDisplayStatus {
                active: true,
                output_name: Some("Virtual Display Driver (Windows)".to_string()),
                driver_hint: "Pilote d'écran virtuel Windows détecté ! Choisissez l'écran secondaire ci-dessus.".to_string(),
                driver_url: Some("https://github.com/VirtualDrivers/Virtual-Display-Driver/releases"),
            }
        } else {
            VirtualDisplayStatus {
                active: false,
                output_name: None,
                driver_hint: "Windows nécessite le pilote gratuit Virtual Display Driver (MttVDD) pour exposer un vrai écran secondaire dans les Paramètres d'affichage.".to_string(),
                driver_url: Some("https://github.com/VirtualDrivers/Virtual-Display-Driver/releases"),
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let has_betterdisplay = std::path::Path::new("/Applications/BetterDisplay.app").exists();
        VirtualDisplayStatus {
            active: false,
            output_name: None,
            driver_hint: if has_betterdisplay {
                "BetterDisplay est installé : créez-y un écran virtuel puis cliquez sur Actualiser.".to_string()
            } else {
                "Sous macOS, utilisez BetterDisplay (ou DeskPad) pour créer un écran virtuel reconnu par macOS, puis cliquez sur Actualiser.".to_string()
            },
            driver_url: Some("https://github.com/waydabber/BetterDisplay/releases"),
        }
    }
}

/// Attempts to create and enable a virtual secondary display recognized by the OS.
pub fn create_virtual_display(
    width: u32,
    height: u32,
    position: VirtualDisplayPosition,
) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("SOMMELIER_VERSION").is_some() {
            return Err(
                "Impossible de créer un écran matériel depuis le conteneur Linux ChromeOS (Crostini). Utilisez l'app sur un PC Windows, macOS ou Linux natif pour ajouter un vrai second écran."
                    .to_string(),
            );
        }

        let xrandr_out = Command::new("xrandr")
            .output()
            .map_err(|e| format!("xrandr introuvable : {e}"))?;
        let text = String::from_utf8_lossy(&xrandr_out.stdout);

        let primary = text
            .lines()
            .find(|l| l.contains(" connected primary "))
            .or_else(|| text.lines().find(|l| l.contains(" connected ")))
            .and_then(|l| l.split_whitespace().next())
            .ok_or_else(|| "Aucun écran principal détecté via xrandr.".to_string())?
            .to_string();

        // Find a VIRTUAL* output first, otherwise any disconnected HDMI/DP/VGA output
        let target = text
            .lines()
            .find(|l| l.starts_with("VIRTUAL") && l.contains(" disconnected"))
            .or_else(|| {
                text.lines().find(|l| {
                    l.contains(" disconnected")
                        && (l.starts_with("HDMI") || l.starts_with("DP") || l.starts_with("VGA"))
                })
            })
            .and_then(|l| l.split_whitespace().next())
            .ok_or_else(|| {
                "Aucune sortie virtuelle disponible dans xrandr. Installez 'xserver-xorg-video-dummy' ou 'evdi' sous Linux X11."
                    .to_string()
            })?
            .to_string();

        let mode_name = format!("SCREENLAN_{width}x{height}");
        let cvt_out = Command::new("cvt")
            .args([width.to_string(), height.to_string(), "60".to_string()])
            .output()
            .map_err(|e| format!("Commande 'cvt' introuvable : {e}"))?;
        let cvt_str = String::from_utf8_lossy(&cvt_out.stdout);
        let modeline_args: Vec<String> = cvt_str
            .lines()
            .find(|l| l.trim_start().starts_with("Modeline"))
            .ok_or_else(|| "Impossible de générer la modeline cvt.".to_string())?
            .split_whitespace()
            .skip(2) // skip "Modeline" and "<W>x<H>_60.00"
            .map(|s| s.to_string())
            .collect();

        let mut newmode_args = vec!["--newmode".to_string(), mode_name.clone()];
        newmode_args.extend(modeline_args);
        let _ = Command::new("xrandr").args(&newmode_args).output();

        let add_status = Command::new("xrandr")
            .args(["--addmode", &target, &mode_name])
            .output()
            .map_err(|e| format!("xrandr --addmode échoué : {e}"))?;
        if !add_status.status.success() {
            return Err(format!(
                "xrandr --addmode refusé : {}",
                String::from_utf8_lossy(&add_status.stderr).trim()
            ));
        }

        let pos_flag = match position {
            VirtualDisplayPosition::RightOfPrimary => "--right-of",
            VirtualDisplayPosition::LeftOfPrimary => "--left-of",
        };
        let enable_status = Command::new("xrandr")
            .args([
                "--output", &target, "--mode", &mode_name, pos_flag, &primary,
            ])
            .output()
            .map_err(|e| format!("xrandr --output échoué : {e}"))?;

        if !enable_status.status.success() {
            return Err(format!(
                "Impossible d'activer {target} : {}",
                String::from_utf8_lossy(&enable_status.stderr).trim()
            ));
        }

        Ok(format!(
            "Écran virtuel {target} ({width}x{height}) créé à côté de {primary} !"
        ))
    }

    #[cfg(target_os = "windows")]
    {
        let _ = (width, height, position);
        // Enable MttVDD device if installed
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-PnpDevice -Class Display | Where-Object { $_.FriendlyName -match 'Virtual|VDD|Indirect' } | Enable-PnpDevice -Confirm:$false",
            ])
            .output()
            .map_err(|e| format!("Erreur PowerShell : {e}"))?;
        if out.status.success() {
            Ok("Écran virtuel Windows activé ! Cliquez sur Actualiser.".to_string())
        } else {
            Err("Pilote Virtual Display Driver (MttVDD) non détecté ou droits administrateur requis. Installez-le via le lien ci-dessous.".to_string())
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = (width, height, position);
        if std::path::Path::new("/Applications/BetterDisplay.app").exists() {
            let _ = Command::new("open").arg("-a").arg("BetterDisplay").spawn();
            Ok("BetterDisplay ouvert : créez votre écran virtuel puis cliquez sur Actualiser.".to_string())
        } else {
            Err("Installez BetterDisplay (lien ci-dessous) pour créer un écran virtuel natif sur macOS.".to_string())
        }
    }
}

/// Disables an active virtual secondary display (Linux X11 / Windows).
pub fn remove_virtual_display(output_name: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let out = Command::new("xrandr")
            .args(["--output", output_name, "--off"])
            .output()
            .map_err(|e| format!("Erreur xrandr : {e}"))?;
        if out.status.success() {
            Ok(format!("Écran virtuel {output_name} désactivé."))
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = output_name;
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-PnpDevice -Class Display | Where-Object { $_.FriendlyName -match 'Virtual|VDD|Indirect' } | Disable-PnpDevice -Confirm:$false",
            ])
            .output()
            .map_err(|e| format!("Erreur PowerShell : {e}"))?;
        if out.status.success() {
            Ok("Écran virtuel Windows désactivé.".to_string())
        } else {
            Err("Impossible de désactiver l'écran virtuel (droits administrateur requis).".to_string())
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = output_name;
        Ok("Désactivez l'écran virtuel directement depuis BetterDisplay.".to_string())
    }
}
