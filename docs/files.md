# Projektdatei, Protokoll und Tabellen

*Zurück zur [README](../README.md)*

- **Öffnen, Speichern**: Die Eingaben stehen als TOML-Text in einer
  Projektdatei mit der Endung `.bjc`. Dateien mit der Endung `.mcalc` aus
  den Versionen 1.x, die MCalc heißen, haben dasselbe Format und lassen sich
  ebenso öffnen und speichern. Eine Projektdatei enthält die Verbindung und die
  gewählten Berechnungen, keine Ergebnisse. `finite_elements = true` heißt, dass
  die FE-Rechnung die Lasten verteilt; fehlt die Zeile, ist es die
  Starrkörpermechanik. Beim Speichern ersetzt das Programm die alte Datei erst,
  wenn die neue vollständig geschrieben ist. Die Angaben zum Projekt für das
  Protokoll stehen unter `[document]` (`project`, `part`, `drawing`,
  `revision`, `checker`). Die Verbindung steht unter
  `joint`: die Körper als `[[joint.bodies]]` mit ihrem Werkstoff, die
  Schraubentypen als `[[joint.fasteners]]` mit Mutter, Senkung und Scheiben
  als Untertabellen, die Lochbilder als `[[joint.patterns]]` mit
  `fastener = <Index des Typs, ab 0>` und ihrem Muster, die Lasten als
  `[[joint.loads]]` und die Angaben der ganzen Verbindung als
  `[joint.assembly]`. Eine Anschlusskonstruktion steht als Untertabelle
  `[joint.bodies.adjoining]` ihres Körpers mit `size_a`, `size_b` (nur beim
  Rechteck), `x`, `z`, `height` und wahlweise `wall`. Eine Ringnut steht als
  `[joint.bodies.groove]` mit `diameter` (Nutmitte), `width`, `depth` und
  wahlweise `force` (O-Ring-Kraft in N/mm, fehlt sie, ist sie 0); ein O-Ring
  steht darunter als `[joint.bodies.groove.ring]` mit `size` (Größencode),
  `pressure` (`inside`, `outside`), `medium` (`liquid`, `gas`), wahlweise
  `own_sizes = true` für eigene Nutmaße, `force` (`hardness`,
  `per_length`) und `hardness` (Shore A). Die Angaben für die
  FE-Rechnung stehen in `[joint.fem]`: die festgehaltene Fläche `support`
  und die Lastfläche `load`, je mit Körperindex `body` und `face`
  (`bottom`, `top`, `outer`; an einer Anschlusskonstruktion `end` für die
  Stirnfläche, `adjoining_outer` und `adjoining_inner` für Außen- und
  Innenmantel),
  die Netzstufe `mesh` (`coarse`, `fine`), wahlweise die Vorspannkraft
  `preload` in N und `cross_section = "free"`, wenn die gehaltene Fläche
  ihren Querschnitt ändern darf, `bolt = "cylinder"` für die Schraube
  als Vollzylinder, `bolt = "solid"` für die Volumenschraube und
  `coupling = "rigid"` für die starre Kopplung von Kopf und Mutter an ihre
  Auflageringe. Die Volumenschraube liest wahlweise `[joint.fem.solid]`:
  `thread` (`core`, `stress`, `nominal`) für den Ersatzdurchmesser des
  freien Gewindes, `bearing = "contact"` für Kontakt mit Reibung unter Kopf
  und Mutter, `head_height` in mm und `divisions` für die Elemente am
  Umfang. Ohne den Abschnitt gelten die Vorgaben; gespeichert wird nur,
  was von ihnen abweicht.
- **CSV-Tabelle**: alle Tabellen des Protokolls in einer Datei, jede unter
  ihrem Titel, für Excel oder LibreOffice Calc. Auf Deutsch trennt das
  Semikolon die Felder und das Komma die Dezimalstellen, auf Englisch Komma
  und Punkt. Die Datei ist UTF-8 mit Kennung am Anfang.
- **PDF-Protokoll**: Nach der Prüfung der Verbindung schreibt das Programm
  ein Protokoll im Format A4. Die erste Seite ist zum Unterschreiben gedacht:
  Schriftfeld mit Projekt, Bauteil, Zeichnungsnummer, Revision und dem
  Verfahren der Lastverteilung, das
  Urteil, zwei Zeilen für Bearbeiter und Prüfer, jede Sicherheit mit
  gefordertem Wert und maßgebender Schraube und die Montagevorgabe mit dem
  Anziehdrehmoment, die bei vielen Prüfungen auf Seite 2 steht. Danach
  folgen die Annahmen und Grenzen mit der Herkunft der
  angesetzten Werte, Draufsicht, alle Eingaben, das Ergebnis der
  Eingabeprüfung und die Ergebnistabellen jeder Berechnung. Das
  Anziehdrehmoment der Montagevorgabe ist auf drei Stellen abgerundet. Die
  Schraubentypen stehen nebeneinander in einer Tabelle mit einer Spalte je
  Typ, bei mehr als drei Typen in weiteren Tabellen. Läuft eine Tabelle über
  die Seite hinaus, beginnt die nächste wieder mit dem Tabellenkopf. Auf
  jeder Seite stehen mindestens zwei Zeilen eines Absatzes und drei Reihen
  einer Tabelle, und Überschriften bleiben bei ihrem Text. Haben in der
  Draufsicht nicht alle Schraubennamen Platz, weist die Zeile darüber
  darauf hin. Der Text des Protokolls ist durchsuchbar.
- **Urteil mit FE-Rechnung**: Das Programm sagt nur so viel zu, wie es
  belegen kann. Deckt die Modellrechnung die Verbindung ab, läuft der
  Nachweis mit ihr als Gegenprobe mit, und Seite 1 zeigt beide Werte
  nebeneinander; maßgebend ist der Wert mit den Kräften der FE-Rechnung.
  Besteht er und die Gegenprobe nicht, steht das Urteil auf Gelb, ebenso
  wenn die Last mehr als 2 % der Trennfuge öffnet, die unter
  Vorspannkraft geschlossen ist. Prüfungen,
  die nur einer der beiden Wege kennt, stehen mit in der Tabelle. Senkkopf
  und Ringnut verlangen Annahmen außerhalb der Richtlinie; mit ihnen bleibt
  es immer bei Gelb. Ein nicht erfüllter Nachweis ist immer rot.
- **Absicherung der FE-Rechnung**: Kommen die Schraubenkräfte allein aus
  der FE-Rechnung, etwa bei unterschiedlichen Nenndurchmessern, gibt es
  keine Gegenprobe. Das Programm sucht dann selbst nach Belegen. Es prüft
  an einem Schnitt durch die Trennfuge, ob Schrauben und Pressung die
  Lasten tragen (auf 2 % genau). Danach rechnet es im Hintergrund zweimal
  weiter: dieselbe Verbindung mit der anderen Netzstufe, bei der jedes
  Urteil gleich bleiben muss und keine Ausnutzung um mehr als 5
  Prozentpunkte wandern darf (sind beide Netze an der Trennfuge fast gleich
  fein, belegt der Vergleich nichts), und einen vereinfachten Fall, den auch
  Blatt 1 beschreibt. Das ist derselbe Aufbau mit einem einzigen
  Schraubentyp unter zentrischem Zug; die Axialkraft jeder Schraube muss
  dort auf 10 % stimmen. Erst wenn alle drei Belege halten, wird das Urteil
  grün. Bei einer einzelnen Schraube folgt die Kraft schon aus dem
  Gleichgewicht, der vereinfachte Fall belegt nichts, und das Urteil bleibt
  gelb. Gelb bleibt es auch, wenn das Modell selbst eine Schwäche hat: Der
  Gleitzustand stellt sich nicht ein, zu viele Knotenpaare wechseln bis
  zuletzt zwischen offen und geschlossen, die vorgegebene Vorspannkraft liegt
  über der kleinsten im Betrieb, oder ein Innendruck biegt den Deckel. Das
  Ergebnis selbst steht sofort da, die Belege kommen nach. Im
  Protokoll haben sie ein eigenes Kapitel.
- **Bilder der FE-Rechnung im Protokoll**: die Vergleichsspannung an der
  ganzen Verbindung und die Pressung der Trennfuge in der Draufsicht, beide
  unter Betriebslast und mit den Farben der 3D-Ansicht. Offene Stellen der
  Trennfuge sind grau.
- **Verspannungsschaubild**: Ergebnisfenster und Protokoll zeigen für jeden
  Schraubentyp, was in der Verbindung steckt, wie in VDI 2230 Blatt 1, Bilder
  5 und 24. Links steht die kleinste Vorspannkraft im Betrieb F_Vmin mit der
  Restklemmkraft F_KRmin und der erforderlichen Klemmkraft F_Kerf, rechts die
  größte mit F_Mzul und F_Smax, beide im selben Maßstab. Ein Balken teilt die
  Axialkraft in F_SA und F_PA. Kein Schaubild gibt es für Schrauben, die über
  die Streckgrenze angezogen werden, für ein Betriebsmoment M_B und für die
  Schraubenkräfte der FE-Rechnung.
- **Prüfsumme der Eingaben**: Sie steht im Schriftfeld des Protokolls und
  im Programm unter **Angaben zum Projekt**. Stimmen beide überein, gehört
  das Protokoll zu genau diesen Eingaben.

Formelzeichen erscheinen im Protokoll und in den Tabellen der Oberfläche mit
tief- und hochgestellten Zeichen. In den Texten stehen sie getippt: `D_A,Gr`
setzt den Index tief, `10^-6` den Exponenten hoch.

Einheiten: mm, N, Nm. Eine positive Schraubenkraft F_A ist Zug.
