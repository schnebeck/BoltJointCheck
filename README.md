# BoltJointCheck

*English version: [README.en.md](README.en.md)*

BoltJointCheck berechnet Mehrschraubenverbindungen in Anlehnung an VDI 2230.
Körper, Schrauben und Lasten stehen in Tabellen, die Verbindung wird daneben in
3D gezeichnet. Das Programm verteilt die Lasten auf die Schrauben, weist jeden
Schraubentyp nach Blatt 1 nach und schreibt ein Protokoll zum Unterschreiben. Wo die
Formeln der Richtlinie enden, rechnet ein eigener FE-Kern mit Kontakt in der
Trennfuge weiter.

![Kreisflansch mit acht Schrauben unter Biegung: links die Eingabetabellen, rechts die 3D-Ansicht mit den Axialkräften der Schrauben und darunter die Ergebnisse](docs/screenshots/flange-circle.png)

Im Bild zieht ein Biegemoment die Schrauben der einen Flanschseite und entlastet
die gegenüberliegenden. Die Farben zeigen die axiale Betriebskraft, darunter
stehen das Urteil und alle Nachweise mit ihrer Reserve.

## Installieren und loslegen

Fertige Programme hängen an den
[Releases](https://github.com/schnebeck/BoltJointCheck/releases):

| Datei | System |
| --- | --- |
| `boltjointcheck` | Linux, x86_64 |
| `boltjointcheck.exe` | Windows, läuft ohne Installation |
| `boltjointcheck-setup.exe` | Windows, Einrichtung ohne Administratorrechte |

Das Programm spricht Deutsch und Englisch. Unter **Datei → Beispiele** liegen
fertige Verbindungen, darunter die Beispiele B1 bis B5 der Richtlinie. Die
[Anleitung](docs/howto.md) führt an drei von ihnen von der Eingabe bis zum
belastbaren Ergebnis.

Projektdateien `.mcalc` der Versionen 1.x, die MCalc heißen, lassen sich
unverändert öffnen und speichern.

## Funktionen

- **Lastverteilung** nach Starrkörpermechanik (Blatt 2, 6.3.1) oder mit finiten
  Elementen (Blatt 2, Abschnitt 7), für Schraubenreihen zusätzlich als elastisch
  gebetteter Balken.
- **Einschraubennachweis** nach Blatt 1, Rechenschritte R2 bis R13, zentrisch und
  exzentrisch, für Durchsteck- und Einschraubverbindungen.
- **Werkstoffe und Normteile** aus Tabellen: Festigkeitsklassen, warmfeste und
  nichtrostende Schrauben, Kopf-, Bohrungs- und Scheibenmaße.
- **Temperatur im Betrieb**, mit Dehngrenzen der Schrauben in der Wärme.
- **Schraube auslegen**: alle Normgrößen und Klassen im Vergleich.
- **Variantenreihe**: ein Wert in Schritten, die Sicherheitsreserve als Kurve.
- **Stapelberechnung**: viele Projekte nacheinander, auch über Nacht oder ohne
  Fenster aus einem Skript.
- **Ausgabe** als PDF-Protokoll und CSV-Tabelle.

![Verspannungsschaubild der Schraube M12: links die kleinste Vorspannkraft mit Restklemmkraft und erforderlicher Klemmkraft, rechts die größte mit der Schraubenkraft](docs/screenshots/joint-diagram.png)

Jeder Schraubentyp bekommt sein Verspannungsschaubild: links die Schraube so
schwach angezogen, wie es im Betrieb vorkommen kann, rechts so stark, wie sie
darf.

![FE-Netz des Flanschs, gefärbt nach der Vergleichsspannung unter Betriebslast, die Verformung 200-fach überhöht](docs/screenshots/fe-stress.png)

Nach einer FE-Rechnung zeigt die Ansicht Spannung, Verschiebung und den Zustand
der Trennfuge auf dem gerechneten Netz.
[Weitere Bilder](docs/calculations.md#fe-rechnung-im-bild)

## Verlässlichkeit

- Die Tests rechnen **B1 bis B5 aus VDI 2230 Blatt 1, Anhang B**, nach. Alle fünf
  erreichen das Gesamturteil der Richtlinie; jede Abweichung ist
  [einzeln besprochen](docs/validation/README.md).
- Auf demselben Netz stimmt der FE-Kern **mit CalculiX** auf etwa 10⁻⁷ überein. An
  einem Flansch mit acht Schrauben weicht seine Zusatzkraft bei gleichem
  Schraubenmodell höchstens 5 % ab von der eines [unabhängig aufgebauten Modells](docs/fe-comparison.md).
- Stammen die Schraubenkräfte aus der FE-Rechnung, läuft die Modellrechnung als
  Gegenprobe mit. Wo es keine gibt, sucht das Programm
  [eigene Belege](docs/files.md) und lässt das Urteil sonst gelb.

## Grenzen

- Die Körper bleiben elastisch, die Verformungen klein. Plastisches Verhalten der
  Bauteile und dynamische Lasten bildet das Modell nicht ab.
- Verspannte Teile sind Rechtecke, Scheiben oder Ringe, entlang einer Achse
  gestapelt, wahlweise mit Rohr oder Block als Anschluss.
- Vorspannkraftverlust durch Kriechen und Relaxation wird nicht berechnet.
- Eine Dauerhaltbarkeit nennt VDI 2230 nur für die Klassen 8.8, 10.9 und 12.9.
- Über die Dichtheit eines O-Rings sagt das Programm nichts aus.
- Das FE-Ergebnis ist eine Ingenieurrechnung, keine zertifizierte Nachweisführung.

## Gewähr und Mitwirkung

Der Code ist nach bestem Wissen und Gewissen geschrieben. Eine Garantie für die
Korrektheit der Ergebnisse kann trotzdem nicht übernommen werden; wer eine
Verbindung auslegt, prüft sie in eigener Verantwortung.

**Tester sind willkommen!** Besonders helfen nachgerechnete Verbindungen aus der
Praxis und Erfahrungen unter Windows. Fehler und Abweichungen bitte als
[Issue](https://github.com/schnebeck/BoltJointCheck/issues) melden, am besten mit
der Projektdatei.

## Dokumentation

| Seite | Inhalt |
| --- | --- |
| [Anleitung](docs/howto.md) | drei Beispiele Schritt für Schritt, Prüfliste vor dem Protokoll |
| [Eingaben und Bedienung](docs/input.md) | jede Tabelle, Zahlenfelder, 3D-Ansicht, Einstellungen |
| [Variantenreihe und Stapel](docs/batch.md) | Reihen, Rechnen über Nacht, Aufruf ohne Fenster |
| [Projektdatei, Protokoll und Tabellen](docs/files.md) | Dateiformat, Aufbau des Protokolls, Urteil |
| [Berechnungen](docs/calculations.md) | Verfahren mit ihren Gleichungen, Nachweis mit FE-Kräften |
| [Validierung](docs/validation/README.md) | Beispiele B1 bis B5 im Vergleich |
| [FE-Kern](docs/fe-kernel.md) | Modell, Genauigkeit, Rechenaufwand |
| [FE-Vergleichsrechnung](docs/fe-comparison.md) | Gegenrechnung mit CalculiX und Code_Aster |
| [Rechenzeit großer FE-Modelle](docs/performance.md) | Grafikkarte, einfache Genauigkeit, Leistungstest |
| [Bauen, Aufbau und Sprachen](docs/building.md) | Quelltext, Installation, weitere Sprachen |

## Selbst bauen

Gebraucht wird nur Docker; die Toolchain steckt im Image.

```sh
./dev image    # Toolchain-Image bauen
./dev test     # alle Tests
./dev linux    # Programm für Linux nach dist/linux
./dev win      # Programm und Einrichtung für Windows nach dist/windows
```

## Normen

Die VDI-Richtlinien und die Normen (unter anderem DIN 13-1, DIN ISO 965-1, DIN EN ISO 898-1, DIN EN ISO 3506-1, DIN EN 10269, DIN EN ISO 4014, 4032, 4762, 7089, 8765, 10642 und DIN EN 20273) sind urheberrechtlich geschützt und nicht Teil des Repositorys. Nachlesen lassen sie sich zum Beispiel in technischen Bibliotheken.

## Lizenz

GPL-3.0-or-later, siehe `LICENSES/GPL-3.0-or-later.txt`.

Idee, Entscheidungen und Tests: Thorsten Schnebeck. Codingtool: Anthropic Claude Opus 5.6, Claude Opus 5.5 und Claude Fable 5.2 (KI-generierter Inhalt).
