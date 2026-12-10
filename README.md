# DaVinci Resolve Updater for Fedora (Rust)

Ein kleines CLI-Tool in Rust, das den Update-Prozess von **DaVinci Resolve** unter **Fedora Linux** automatisiert.

## Was das Tool macht
1. Sucht automatisch nach der heruntergeladenen `DaVinci_Resolve_*.zip` im `Downloads`-Ordner.
2. Entpackt das Archiv und macht die `.run`-Installationsdatei ausführbar.
3. Startet den offiziellen Installer mit `SKIP_PACKAGE_CHECK=1` (umgeht den Fedora `zlib-ng-compat`-Konflikt).
4. Verschiebt nach der Installation die veralteten `glib2`-Bibliotheken in `/opt/resolve/libs/_disabled`, damit Resolve mit den System-Bibliotheken von Fedora startet.

## Voraussetzungen
* **Fedora Linux** (mit `unzip` und `zlib-ng-compat` installiert)
* **Rust / Cargo** zum Kompilieren

## Installation & Build

```bash
# Repository klonen
git clone https://github.com/Mohammad049-mm/resolve-updater.git
cd resolve-updater

# Release-Binary kompilieren
cargo build --release

# Optional: Systemweit verfügbar machen
sudo cp target/release/resolve-updater /usr/local/bin/
```

## Verwendung
1. Lade die aktuelle Linux-Version von DaVinci Resolve von der offiziellen Blackmagic-Website in deinen `Downloads`-Ordner herunter.
2. Führe den Updater aus:
   ```bash
   sudo resolve-updater
   ```
   *(Falls nicht nach `/usr/local/bin/` kopiert: `sudo ./target/release/resolve-updater`)*
