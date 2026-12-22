# Bauen, Aufbau und Sprachen

*English version: [building.en.md](building.en.md)*

## Bauen

Alle Schritte laufen in einem Docker-Image mit der Rust-Toolchain für Linux
und Windows. Auf dem Rechner selbst wird nur Docker gebraucht.

```sh
./dev image    # Toolchain-Image bauen
./dev test     # alle Tests
./dev lint     # rustfmt, clippy, Textprüfung
./dev linux    # dist/linux/boltjointcheck mit install.sh, boltjointcheck.desktop, .xml und .png
./dev win      # dist/windows/boltjointcheck.exe und boltjointcheck-setup.exe, mit Prüfung der importierten Bibliotheken
./dev shot     # Oberfläche ohne Bildschirm starten, Bild nach dist/shot.png
```

Das Windows-Programm ist eine einzelne Datei ohne Installation: Texte und
Schrift sind eingebettet, importiert werden nur Bibliotheken, die zu Windows
gehören. `./dev win` bricht ab, wenn das nicht mehr gilt.

`boltjointcheck-setup.exe` ist das Einrichtungsprogramm für Windows. Es trägt
`boltjointcheck.exe` in sich und braucht keine Administratorrechte; alles gilt nur für
den angemeldeten Benutzer:

- Programm nach `%LOCALAPPDATA%\Programs\BoltJointCheck`, dazu eine Kopie des
  Einrichtungsprogramms zum Entfernen,
- Beispiele über `boltjointcheck.exe --write-examples` nach `BoltJointCheck\Beispiele` in den
  Dokumenten,
- Eintrag „BoltJointCheck“ im Startmenü des Benutzers,
- Dateizuordnung `.bjc` und `.mcalc` und Eintrag unter Einstellungen › Apps in
  `HKEY_CURRENT_USER`.

Ein zweiter Lauf ersetzt die Installation und ergänzt fehlende Beispiele;
vorhandene bleiben unverändert. Ein installiertes MCalc, so heißen die Versionen 1.x, wird
entfernt, unter Linux ebenso durch `install.sh`. Seine Einstellungen
übernimmt BoltJointCheck beim ersten Start, seine Dateien in den Dokumenten
bleiben. Entfernen über Einstellungen › Apps oder
`boltjointcheck-setup.exe --uninstall` löscht Programm, Einrichtungsprogramm, Startmenüeintrag und
Registrierung. Der Programmordner verschwindet, wenn nichts Fremdes darin
liegt; der Ordner `BoltJointCheck` in den Dokumenten bleibt. Ohne eingebettetes
Programm (Bau ohne `BJC_SETUP_PAYLOAD`) kopiert das Einrichtungsprogramm die
`boltjointcheck.exe`, die neben ihm liegt.

Unter Linux richtet `sh install.sh` im Ordner `dist/linux` das Programm für
den angemeldeten Benutzer ein: `boltjointcheck` nach `~/.local/bin`, das Symbol nach
`~/.local/share/icons` und den Menüeintrag `boltjointcheck.desktop` nach
`~/.local/share/applications`. Der Dateityp in `~/.local/share/mime` ordnet dem
Programm die Endungen `.bjc` und `.mcalc` zu, ein Doppelklick auf eine
Projektdatei öffnet sie also. Das Fenster meldet sich mit der Kennung
`boltjointcheck`; über diesen Eintrag zeigt auch eine Wayland-Sitzung das Symbol am
Fenster. `sh install.sh --remove` nimmt alles wieder heraus.

## Aufbau

| Pfad | Inhalt |
| --- | --- |
| `crates/bjc-core` | Modell der Verbindung, Eingabeprüfung, Berechnungen, Ergebnistabellen; ohne Oberfläche |
| `crates/bjc-fem` | FE-Kern: Vernetzer für den Körperstapel mit Netzprüfung, Verbindungsmodell mit Kontakt und Schrauben, Abbruch der Runden bei ruhenden Ergebnissen, Lager und Ergebnisse; von der Oberfläche unabhängig. Den Raum füllt die Bibliothek [tet-mesher](https://github.com/schnebeck/tet-mesher) mit Tetraedern, Zehn-Knoten-Tetraeder, Kontaktrunden und dünnbesetzten Cholesky-Löser liefert die Bibliothek [fem-contact](https://github.com/schnebeck/fem-contact); BoltJointCheck nutzt tet-mesher 0.3.0 und fem-contact 0.6.2 |
| `crates/bjc-app` | Oberfläche mit egui: Eingabetabellen, 3D-Ansicht, Ergebnistabellen, Dateibefehle, PDF-Protokoll |
| `crates/bjc-l10n` | Sprachdateien laden, Sprache wählen, Texte nachschlagen |
| `locales` | Texte der Oberfläche und des Protokolls, eine Datei je Sprache |
| `crates/bjc-setup` | Einrichtungsprogramm für Windows |
| `samples` | Beispiele als Projektdateien; Teil des Programms und Eingabe der Tests |
| `docker` | Toolchain-Image |
| `tools` | Textprüfung, Bildschirmaufnahme, Prüfung der Windows-Datei |
| `tools/fem_reference` | FE-Vergleichsrechnung mit gmsh, CalculiX und Code_Aster |

Texte der Oberfläche stehen ausschließlich in `locales/`. Programmdateien sind
ASCII; `tools/check_text.py` prüft das und die Schreibung der Umlaute gegen das
Wörterbuch des Systems.

## Sprachen

Jede Sprache ist eine Datei `locales/<Kürzel>.toml`: `de.toml` für Deutsch,
`en.toml` für Englisch. Beide sind eigenständig geschrieben, nicht
auseinander übersetzt. Das Programm liest alle Dateien des Ordners beim
Bauen ein, auch das Einrichtungsprogramm für Windows. Für einen einzelnen
Start setzt die Umgebungsvariable `BJC_LANGUAGE` die Sprache, etwa
`BJC_LANGUAGE=en boltjointcheck`; sie geht der Wahl in den Einstellungen vor.

Eine weitere Sprache braucht keine Zeile Code:

1. `locales/en.toml` unter dem zweibuchstabigen Sprachkürzel kopieren, etwa
   `locales/fr.toml`.
2. Unter `[language]` bei `name` den Namen der Sprache in ihr selbst
   eintragen.
3. Jeden Text in der neuen Sprache formulieren. Schlüssel, Platzhalter
   `{0}`, `{1}` … und Formelzeichen bleiben stehen; `[format]` legt
   Dezimalzeichen und Datum fest. Namen in den Beispielen lassen sich in
   einem Abschnitt `[names]` übertragen, wie in `de.toml`.
4. Das Programm bauen. Die Sprache erscheint von selbst in der Auswahl.

Die Tests prüfen, dass jede Sprache alle Schlüssel hat, dieselben
Platzhalter füllt und dieselben Formelzeichen schreibt, und dass die
Schrift des Protokolls jedes Zeichen enthält.
