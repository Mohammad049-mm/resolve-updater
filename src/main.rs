use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // 1. Prüfen, ob libxcrypt-compat installiert ist (falls nicht, installieren)
    ensure_package_installed("libxcrypt-compat");

    // 2. Downloads-Ordner ermitteln
    let home = env::var("SUDO_USER")
        .map(|user| format!("/home/{}", user))
        .unwrap_or_else(|_| env::var("HOME").unwrap_or_else(|_| "/root".to_string()));
    let downloads_dir = Path::new(&home).join("Downloads");

    println!("Suche nach DaVinci Resolve ZIP in {:?}...", downloads_dir);

    // 3. Neueste DaVinci ZIP-Datei finden
    let zip_path = match find_file(&downloads_dir, "DaVinci_Resolve_", ".zip") {
        Some(path) => path,
        None => {
            eprintln!("Keine DaVinci_Resolve_*.zip in {:?} gefunden!", downloads_dir);
            return;
        }
    };
    println!("Gefunden: {:?}", zip_path);

    // 4. ZIP-Datei entpacken
    println!("Entpacke ZIP-Datei...");
    let unzip_status = Command::new("unzip")
        .arg("-o")
        .arg(&zip_path)
        .arg("-d")
        .arg(&downloads_dir)
        .status()
        .expect("Fehler beim Starten von unzip");

    if !unzip_status.success() {
        eprintln!("Entpacken fehlgeschlagen!");
        return;
    }

    // 5. Entpackte .run-Datei finden & ausführbar machen
    let run_path = match find_file(&downloads_dir, "DaVinci_Resolve_", ".run") {
        Some(path) => path,
        None => {
            eprintln!("Keine .run-Datei nach dem Entpacken gefunden!");
            return;
        }
    };

    let mut perms = fs::metadata(&run_path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&run_path, perms).expect("Konnte Rechte nicht setzen");

    // 6. Offiziellen Installer ausführen
    println!("Starte DaVinci Installer (bitte Anweisungen folgen)...");
    let install_status = Command::new(&run_path)
        .env("SKIP_PACKAGE_CHECK", "1")
        .arg("-i")
        .status()
        .expect("Fehler beim Ausführen des Installers");

    if !install_status.success() {
        eprintln!("Installation wurde abgebrochen oder ist fehlgeschlagen.");
        return;
    }

    // 7. Fedora-Fix anwenden (Bibliotheken verschieben)
    println!("Wende Fedora-Bibliotheken-Fix an...");
    apply_fedora_fix();

    println!("Fertig! Du kannst DaVinci Resolve jetzt starten.");
}

fn ensure_package_installed(pkg: &str) {
    // Schnelle Prüfung über rpm -q (dauert nur Millisekunden)
    let is_installed = Command::new("rpm")
        .arg("-q")
        .arg(pkg)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !is_installed {
        println!("Installiere fehlendes Paket: {}...", pkg);
        let status = Command::new("dnf")
            .args(["install", "-y", pkg])
            .status()
            .expect("Fehler beim Ausführen von dnf");

        if !status.success() {
            eprintln!("Warnung: Konnte {} nicht automatisch installieren.", pkg);
        }
    }
}

fn find_file(dir: &Path, prefix: &str, suffix: &str) -> Option<PathBuf> {
    fs::read_dir(dir).ok()?.flatten().find_map(|entry| {
        let path = entry.path();
        let name = path.file_name()?.to_string_lossy();
        if name.starts_with(prefix) && name.ends_with(suffix) {
            Some(path)
        } else {
            None
        }
    })
}

fn apply_fedora_fix() {
    let libs_dir = Path::new("/opt/resolve/libs");
    let disabled_dir = libs_dir.join("disabled-libraries");

    if let Err(e) = fs::create_dir_all(&disabled_dir) {
        eprintln!("Fehler beim Erstellen von disabled-libraries: {}", e);
        return;
    }

    let prefixes = [
        "libglib-2.0.so",
        "libgio-2.0.so",
        "libgmodule-2.0.so",
        "libgobject-2.0.so",
    ];

    if let Ok(entries) = fs::read_dir(libs_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();

            if prefixes.iter().any(|&p| name_str.starts_with(p)) {
                let target = disabled_dir.join(&file_name);
                match fs::rename(entry.path(), &target) {
                    Ok(_) => println!("Verschoben: {}", name_str),
                    Err(e) => eprintln!("Fehler bei {}: {}", name_str, e),
                }
            }
        }
    }
}
