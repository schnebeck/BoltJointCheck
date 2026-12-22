# Variantenreihe und Stapel

*English version: [batch.en.md](batch.en.md)*

## Variantenreihe

Ab welcher Dicke hält die Verbindung, wie viel Last verträgt sie noch? Der
Knopf **Variantenreihe** neben „Verbindung prüfen und berechnen“ ändert einen
Wert in Schritten und zeichnet die Sicherheitsreserve der Prüfungen darüber.
Die Modellrechnung braucht dafür nur einen Augenblick.

- **Werte**: Dicke und Außenmaße eines Körpers, Lochkreis, Abstand und Zahl der
  Schrauben, alle Lasten oder eine einzelne in Prozent, die Reibungszahlen, der
  Anziehfaktor und die Ausnutzung beim Anziehen. Schraubengröße und
  Festigkeitsklasse vergleicht **Schraube auslegen**.
- **Was mitgeht**: Ändert sich eine Dicke, nimmt die Schraube die passende
  Normlänge, und Lasten auf der Außenseite des Körpers wandern mit. Reihen und
  Raster wachsen um ihre Mitte. Beides lässt sich abschalten.
- **Lesen**: Unter dem Diagramm steht, für welche Werte alle Prüfungen erfüllt
  sind. Gerechnet sind die Punkte, zwischen ihnen schätzt das Programm nichts.
  Ein Klick stellt eine Variante der vorhandenen Verbindung gegenüber,
  **Übernehmen** setzt ihren Wert ein.
- **Mit FE-Rechnung**: Das Kästchen **FEM-Stapelberechnung** gibt die Varianten
  an den Stapel. Sie bekommen einen eigenen Ordner; vorhandene Dateien
  überschreibt das Programm dabei nicht. Sind sie gerechnet, zeigt
  **Variantenreihe** im Stapelfenster dieselbe Kurve mit den FE-Ergebnissen.

Wo die Modellrechnung nicht gilt, etwa beim Abheben, steht statt eines Punkts
ein Kreuz. Eine Reihe hat höchstens 50 Varianten. Die Temperatur fehlt unter den
Werten, weil eingegebene Warmfestigkeiten nur für eine Temperatur gelten.

## Stapel

Viele Varianten oder lange FE-Rechnungen laufen am besten, wenn niemand
wartet. **Datei → Stapelberechnung** rechnet eine Liste von Projekten
nacheinander und zeigt alle Ergebnisse in einer Tabelle.

- **Füllen**: Projektdateien oder einen Ordner hinzufügen. **Datei → Zum
  Stapel hinzufügen** speichert eine Kopie der aktuellen Eingabe und
  legt sie dazu; das offene Projekt bleibt, wie es ist. Das Programm prüft jede
  Eingabe sofort, ein Fehler zeigt sich also vor dem Start. Die Spalte
  „Rechnung“ nennt, ob ein Projekt mit FE rechnet und auf welcher Netzstufe.
  „FE grob und fein“ steht bei Verbindungen ohne Modellrechnung: Zur Absicherung
  laufen dort beide Netze, was viele Minuten dauern kann.
- **Rechnen**: Zuerst laufen die Projekte ohne FE-Rechnung, zuletzt die mit
  den längsten Rechnungen, jedes in einem eigenen Prozess. Bricht eines ab oder
  erreicht es die Zeitgrenze, laufen die übrigen weiter. Das Programm muss
  geöffnet bleiben und hält den Rechner auf Wunsch wach. Das Hauptfenster
  bleibt bedienbar, und was währenddessen in den Stapel kommt, rechnet mit.
- **Ergebnisse**: Was Aufmerksamkeit braucht, steht oben, mit der geringsten
  Sicherheitsreserve und ihrer Prüfung. Das Urteil in Worten oder die Fehler der Eingabe
  erscheinen, wenn der Zeiger auf dem Ergebnis steht. Ein Doppelklick auf den Namen öffnet das
  Projekt mit seinem Ergebnis, bei einer FE-Rechnung auch mit Verformung und
  Pressung, ohne neu zu rechnen.
- **Fortsetzen**: Jedes Ergebnis wird sofort gespeichert. Nach dem Anhalten,
  einem Stromausfall oder dem Schließen des Programms rechnet der nächste Start nur, was
  offen ist: Projekte ohne Ergebnis, mit geänderter Eingabe, an der Zeitgrenze
  beendete und solche, denen ein gewünschtes Protokoll fehlt.

Der Ordner der Ergebnisse heißt `Ergebnisse` und liegt neben dem ersten
Projekt, solange kein anderer gewählt ist. Er enthält je Projekt das
PDF-Protokoll, die CSV-Tabellen und eine Ergebnisdatei `.bjcr`. Diese Datei gilt
nur für die Eingabe und die Programmversion, mit der sie entstanden ist. Die
Projektdateien selbst liest der Stapel nur.

## Rechnen ohne Fenster

Ohne Fenster rechnet das Programm mit `--report`:

```sh
boltjointcheck --report Verbindung.bjc Ergebnis.pdf
boltjointcheck --report Verbindung.bjc Ergebnis.csv --limit 600
```

Es öffnet das Projekt, prüft und rechnet wie im Fenster, die FE-Rechnung
eingeschlossen, und schreibt das Protokoll oder die Tabellen. Eine Datei, die
schon da ist, wird ersetzt. `--limit` begrenzt die Rechenzeit in Sekunden,
ohne Angabe auf eine Stunde. Das Ergebnis steht im Endestatus:

| Status | Bedeutung |
| --- | --- |
| 0 | alle Nachweise erfüllt |
| 1 | gerechnet, aber ein Nachweis ist nicht erfüllt oder verlangt ein Urteil |
| 2 | Aufruf unvollständig |
| 3 | Projekt nicht lesbar, Eingaben mit Fehlern oder Datei nicht schreibbar |
| 4 | Zeitgrenze überschritten |

Unter Windows gehört das Programm zu keiner Konsole: In einer Stapeldatei
wartet `start /wait boltjointcheck.exe --report …` auf das Ende, der Status
steht danach in `%ERRORLEVEL%`; Meldungen erscheinen dort nicht.

Einen ganzen Ordner rechnet `--batch`:

```sh
boltjointcheck --batch Varianten --limit 1800
```

Jedes Projekt des Ordners, das noch kein gültiges Ergebnis hat, wird
gerechnet, dieselbe Rechnung wie im Fenster **Stapelberechnung** (siehe
[Stapel](#stapel)). Protokolle, Tabellen und die Übersicht
`Übersicht.csv` stehen danach im Unterordner `Ergebnisse`; das Fenster zeigt
sie ebenfalls, sobald die Projekte in seinem Stapel liegen. `--limit` gilt hier
je Projekt. Status 0 heißt, dass alle Projekte alle Nachweise erfüllen, 1, dass
eines sie nicht erfüllt, ein Urteil verlangt oder kein Ergebnis hat; 2 und 3
bedeuten dasselbe wie bei `--report`.
