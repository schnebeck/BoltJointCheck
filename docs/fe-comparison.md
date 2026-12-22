# FE-Vergleichsrechnung

*Zurück zur [README](../README.md)*

`tools/fem_reference` rechnet eine Projektdatei als Volumenmodell nach, die
Modellklasse III nach VDI 2230 Blatt 2. Es dient als Vergleich für die
Rechenmodelle des Programms und gehört nicht zum Programm selbst.

- **Geometrie**: Körper als Prismen mit ihren Bohrungen d_h und Senkungen,
  Schrauben als Vollkörper aus Schaft (d) und Kopf (d_W); Senkkegel und
  Senkköpfe bildet es nicht nach. Bei der Einschraubverbindung ist der
  eingeschraubte Gewindebereich fest mit dem
  ersten Körper verbunden, bei der Durchsteckschraubverbindung liegt eine
  Mutter als Vollkörper auf. Unter dem ersten Körper kann eine anschließende
  Rohrwand stehen.
- **Netz**: gmsh, quadratische Tetraeder, fein um die Schraubenachsen, mit
  einer harten Grenze für die Knotenzahl.
- **Rechnung**: CalculiX. Kontakt mit Reibung in der Trennfuge und unter Kopf
  und Mutter. Schritt 1 spannt jede Schraube mit der Montagevorspannkraft vor,
  Schritt 2 hält die dabei erreichte Verkürzung fest und bringt die
  Betriebslast auf.
- **Ergebnis**: je Schraube Vorspannkraft, Schraubenkraft unter Last, F_SA als
  Differenz und das Zusatzbiegemoment in drei Schnitten des Schafts, als
  Tabelle und als `bolts.csv`. `job.frd` lässt sich in FreeCAD öffnen.
- **Schnittgrößen**: Kraft und Moment eines Schnitts sind die Summe der
  Knotenkräfte K_e · u_e, mit denen die Elemente auf einer Seite des Schnitts
  auf dessen Knoten drücken (`exact.py`), wie im FE-Kern. Sie stehen im
  Gleichgewicht mit der Lösung: Im Vorspannschritt ist die Normalkraft in
  jedem Schnitt die Vorspannkraft auf 0,2 N. Die Schnittsummen von CalculiX
  (`*SECTION PRINT`) integrieren die auf die Knoten extrapolierten Spannungen
  und sind es nicht: An der Durchsteckschraube der Prüfung unten ergeben
  sie unter Vorspannkraft 20068, 19999 und 20063 N statt 20000 N. In
  Flanschen mit Biegung weichen die Biegemomente auf groben Netzen um
  einige Prozent von den Gleichgewichtswerten ab.

Was die Projektdatei nicht enthält, steht in einer Falldatei unter
`tools/fem_reference/cases`: Vorspannkraft, Lagerung, Ort der Lasteinleitung,
Netzgrößen. Gebraucht werden Python ab 3.11 sowie gmsh und CalculiX, entweder
aus dem FreeCAD-Flatpak oder vom Suchpfad; `BJC_FEM_GMSH` und
`BJC_FEM_CCX` nennen andere Aufrufe.

```sh
python3 tools/fem_reference/run.py tools/fem_reference/cases/flange-ring-fine.toml
python3 tools/fem_reference/check_sleeve.py     # Hülse gegen Gl. (49)
python3 tools/fem_reference/check_joint.py      # Vorspannkraft und Kraftverhältnis
python3 tools/fem_reference/compare_flange.py   # Flansch gegen Starrkörpermechanik
python3 tools/fem_reference/check_plates.py     # Plattennachgiebigkeit freier Platten
python3 tools/fem_reference/check_tapped.py     # Plattennachgiebigkeit einer Einschraubverbindung
python3 tools/fem_reference/check_thread.py     # Schraube und Platten mit geschnittenem Gewinde
python3 tools/fem_reference/check_solid.py      # Volumenschraube in Platten, mit und ohne Scheiben
```

Die Dateien eines Falls liegen in `dist/fem/<Fall>/`. Jeder Aufruf von gmsh
und CalculiX läuft mit Zeitgrenze, CalculiX höchstens 25 Minuten.

`check_plates.py` rechnet die Plattennachgiebigkeit frei liegender Platten
ohne Schraube: zwei Stahlplatten, 15 und 20 mm dick, rund mit dem
Außendurchmesser D_A, unter einer M12 in der Bohrung 13,5 mit d_W = 16,6, als
Viertelmodell aus quadratischen Tetraedern mit Kanten von 0,5 mm an den
Auflageringen. Kopf und Mutter drücken als gleichmäßige Pressung auf ihre
Auflageringe, wie die verteilende Kopplung, oder über einen starren Ring;
sonst hält und belastet nichts die Platten. δ_P = 2 · U / F² folgt aus der
Formänderungsenergie U unter der Schraubenkraft F. Vor jeder Rechnung
vergleicht es das Volumen des Netzes mit dem des Körpers: Eine Bohrung, die
der Vernetzer mit Werkstoff gefüllt hat, fällt dort auf.

`check_tapped.py` rechnet dieselbe Größe für eine Einschraubverbindung: eine
Stahlplatte von 20 mm auf einem Grundkörper von 40 mm, beide rund mit
D_A = 120 mm, die Bohrung 13,5 durch beide und 17,5 mm Einschraublänge. Der
Kopf drückt als gleichmäßige Pressung auf seinen Ring, die Einschraublänge
zieht die Wand der Bohrung mit gleichmäßigem Schub nach oben; so misst auch
der FE-Kern mit verteilender Kopplung. Ergebnis 0,428 · 10⁻⁶ mm/N, der
FE-Kern 0,429 · 10⁻⁶ mm/N (grob) und Blatt 1 0,262 · 10⁻⁶ mm/N.

`check_thread.py` rechnet Schraube und Platten zusammen, rotationssymmetrisch
mit dem Gewinde nach ISO 68-1 als Ringen: Die Flanken von Schraube und
Grundkörper berühren sich mit Reibung 0,12, Spitzen und Gründe haben Spiel.
Die Schraube hat ihren Schaft, darunter den Kern d_3 und das Außengewinde
über die Einschraublänge; der Kopf fehlt, sie wird an ihrer Stirnfläche in
der Höhe der Kopfauflage gezogen, der Kopfring wird gedrückt. Die
Nachgiebigkeit zwischen beiden Flächen umfasst Platten, Grundkörper, Gewinde
und Schraube unterhalb des Kopfs, in 10⁻⁶ mm/N bei Kanten von 0,06 mm am
Gewinde:

| Fall | Vergleichsrechnung | Blatt 1 | FE-Kern ohne l_M | FE-Kern mit l_M |
| --- | --- | --- | --- | --- |
| M12, Platte 20 mm, Grundkörper 40 mm, Einschraublänge 17,5 mm | 1,931 | 1,888 (−2,2 %) | 1,884 (−2,4 %) | 2,055 (+6,4 %) |
| dieselbe mit Platte 10 mm | 1,339 | 1,304 (−2,6 %) | 1,295 (−3,2 %) | 1,466 (+9,5 %) |
| dieselbe mit Einschraublänge 10,5 mm | 1,959 | 1,888 (−3,7 %) | 1,898 (−3,1 %) | 2,069 (+5,6 %) |
| M20, Platte 30 mm, Grundkörper 60 mm, Einschraublänge 30 mm | 1,031 | 1,034 (+0,3 %) | 1,014 (−1,6 %) | 1,116 (+8,3 %) |

Die Werte des FE-Kerns sind δ_S − δ_SK + δ_P auf dem feinen Netz, die von
Blatt 1 ebenso. Mit l_M zählt der FE-Kern den Grundkörper um das Gewinde
zweimal. Ohne l_M liegt er 2 bis 3 % zu steif; die Gewindeflanken bildet
sein Netz nicht ab.

`check_solid.py` rechnet die Volumenschraube M12 mit Mutter in den Platten
von `check_plates.py` rotationssymmetrisch, so wie der FE-Kern sie aufbaut:
Kopf und Mutter als Zylinder mit d_W, Schaft mit d über 25 mm, darunter der
Kern d_3. Kopf und Mutter haften an dem, worauf sie liegen, die Platten
aneinander; Scheiben ISO 7089 von 2,5 mm liegen mit Reibung 0,12 auf den
Platten. Die Schraube ist in der Mitte der Klemmlänge geschnitten und wird
dort gleichmäßig zusammengezogen. Der Außenrand der unteren Platte ist
gehalten, der Außenrand der oberen bewegt sich als starrer Ring; so stehen
Halte- und Lastfläche auch in den Fällen `solid-plates.bjc` und
`solid-washers.bjc`. Nachgiebigkeit δ_S + δ_P in 10⁻⁶ mm/N bei Kanten von
0,1 mm an den Auflagen, dahinter δ_P als Annäherung der beiden Auflageringe:

| Fall | Vergleichsrechnung | FE-Kern grob | FE-Kern fein | Blatt 1 |
| --- | --- | --- | --- | --- |
| M12, Platten 15 und 20 mm | 2,984 / 0,585 | 2,954 (−1,0 %) / 0,563 | 2,946 (−1,3 %) / 0,563 | 3,110 / 0,542 |
| dieselbe mit Scheiben | 3,511 / 0,777 | 3,516 (+0,1 %) / 0,793 | 3,511 (0,0 %) / 0,793 | 3,447 / 0,559 |

Die Schraube allein, die Differenz, ist in der Vergleichsrechnung 2,399 und
2,734 · 10⁻⁶ mm/N, 7 und 5 % unter Blatt 1; der FE-Kern trifft sie auf
0,7 %, wenn er das Gewinde wie sie fest verbindet. Ein Test prüft beide Fälle auf beiden Netzen. Die Platten misst die
Volumenschraube in der Rechnung mit Lagerung. Liegt die Lastfläche, wie
voreingestellt, auf der ganzen Oberseite der obersten Platte, koppelt sie die
Platte rund um den Kopf starr; δ_P fällt in diesem Fall um rund ein Viertel
kleiner aus als in der Vergleichsrechnung.

Die Vorspannkraft wirkt in einem Schnitt in Schaftmitte: Die Knoten der
unteren Schafthälfte in dieser Ebene sind verdoppelt und über Gleichungen
wieder angebunden, die nur die gemeinsame Verkürzung in Achsrichtung
freilassen. Der Vorspannquerschnitt von CalculiX (`*PRE-TENSION SECTION`)
überträgt in einem Tetraedernetz nur einen Bruchteil der Kraft, weil Elemente,
die die Schnittebene nur mit einer Kante oder Ecke berühren, verbunden bleiben.

| Prüfung | Erwartet | Erhalten | Abweichung |
| --- | --- | --- | --- |
| Hülse 30/20 × 40, E = 210000 N/mm², unter 10 kN: Nachgiebigkeit nach VDI 2230 Blatt 1, Gl. (49) | 4,8504 · 10⁻⁷ mm/N | 4,8504 · 10⁻⁷ mm/N | unter 0,01 % |
| Durchsteckschraube M10 mit zwei Hülsen 15/11 × 20, F_V = 20 kN: Normalkraft in den drei Schaftschnitten | 20000 N | 19999,8 N, 20000,1 N, 20000,0 N | unter 0,01 % |
| dieselbe Verbindung, F_A = 5 kN an Kopf und Mutter (n = 1): F_SA / F_A gegen Φ_K von BoltJointCheck | 0,379 | 0,480 | +26,6 % |
| dieselbe Verbindung: F_SA / F_A gegen δ_P / (δ_S + δ_P) mit δ_S = l_K / (E_S · A_N) | 0,484 | 0,480 | −0,9 % |

Die Abweichung zu Φ_K von BoltJointCheck stammt aus der Schraube: Das Modell rechnet
einen glatten Zylinder mit dem Nenndurchmesser, BoltJointCheck nach VDI 2230 Blatt 1
zusätzlich mit dem Gewindekern im freien Gewinde und den Ersatzlängen für
Kopf, eingeschraubtes Gewinde und Mutter. Die Summe δ_S + δ_P ist im Modell
13,4 % kleiner. Das Modell ist nicht an BoltJointCheck angepasst.

Der Flansch aus `samples/flange-circle.bjc` (8 × M6 auf Lochkreis 180,
F_V = 10959 N je Schraube, Biegemoment 2400 N·m) liegt als vier Fälle vor: der
erste Körper als Ring mit dem Moment über eine starre Kopplung seiner
Unterseite, und mit dem Rohr der Projektdatei (Außendurchmesser 220,
Wanddicke 12, Höhe 30) mit dem Moment am Rohrende; jeweils auf zwei Netzen.
Der Deckel ist an seinem Außenzylinder festgehalten. Zusatzkraft F_SA in N,
Schraube S-1 auf der Zugseite:

| Schraube | Ring, grob | Ring, fein | Rohr, grob | Rohr, fein | Φ_K · F_A, Starrkörper |
| --- | --- | --- | --- | --- | --- |
| S-1 | 197 | 211 | 243 | 258 | 1476 |
| S-2 | 113 | 118 | 137 | 143 | 1044 |
| S-3 | 3 | 2 | 4 | 2 | 0 |
| S-4 | 18 | 20 | 11 | 12 | 0 |
| S-5 | 32 | 34 | 19 | 21 | 0 |

Die Netze haben 31622 und 41349 Knoten (Ring) sowie 32991 und 42921 Knoten
(Rohr); S-6 bis S-8 spiegeln S-4 bis S-2 bis auf 2 N.
`compare_flange.py` druckt dazu die Zusatzbiegemomente und schreibt alle
Werte nach `dist/fem/flange-summary.csv`.

gmsh meldet in den feinen Netzen 9 (Ring) und 5 (Rohr) gekrümmte Elemente,
deren Jacobi-Determinante an Knoten negativ ist. An den Integrationspunkten
ist sie bei allen Elementen positiv, CalculiX rechnet sie ohne Meldung; die
Spannungen dieser Elemente sind nicht verwertbar. In den groben Netzen ist
sie bei einzelnen Elementen auch an Integrationspunkten negativ, und CalculiX
bricht ab. Diese Netze haben deshalb gerade Elementkanten, die Mittelknoten
liegen auf den Sehnen (`straight_edges = true` im Abschnitt `[mesh]` der
Falldatei).

Annahmen des Modells: Querkontraktionszahl der Körper nach ihrem Werkstoff, der Schrauben 0,3; Schaft
durchgehend mit dem Nenndurchmesser, ohne Gewindekern und ohne Gewindegänge;
Kopfhöhe d beim Zylinderkopf, sonst 0,7 · d; Mutterhöhe 0,9 · d; Scheiben
sind nicht enthalten; Kontaktsteifigkeit 2 · 10⁶ N/mm³, Haftsteifigkeit der
Reibung ein Zehntel davon (`stick_share` im Abschnitt `[contact]` der
Falldatei). Mit der vollen Kontaktsteifigkeit als Haftsteifigkeit, wie im
FE-Kern, ändert sich M_SA in einer Flanschverbindung, deren Trennfuge fast
überall gleitet, um höchstens 0,9 %. Bei einer Einschraubverbindung füllt
der erste Körper die Gewindebohrung bis zum Nenndurchmesser und teilt mit dem
eingeschraubten Gewinde die Knoten; mit `thread = "tie"` im Abschnitt
`[contact]` behält er die Durchgangsbohrung d_h, und die Gewindefläche ist
über den Spalt an die Bohrungswand gebunden, wie im FE-Kern. Gebundene
Flächen (`thread = "tie"`, `head = "tie"`) koppelt `tie.py` mit eigenen
Gleichungen: Jeder Knoten folgt dem nächsten Punkt der Gegenfläche, auch am
Rand, wo die Projektion von `*TIE` in CalculiX ganze Knotenringe frei lässt.
Mit `through = true` geht die Gewindebohrung wie im FE-Kern durch den ersten
Körper. Jedes Teil hängt an
neun Federn von 1 N/mm, damit vor dem Schließen der Kontakte kein Teil frei
ist.

## Gleiches Netz in beiden Rechenprogrammen

`tools/fem_reference/same_mesh.py` prüft den FE-Kern am eigenen Netz: Das
Beispielprogramm `same_mesh` des Kerns vernetzt eine Projektdatei, löst seine
Modelle und schreibt jedes als CalculiX-Eingabe mit dem Ergebnis des Kerns
daneben. CalculiX löst dieselben Knoten, Elemente, Lager, Kopplungen, Federn
und Lasten; verglichen wird Knoten für Knoten und Schraube für Schraube.
CalculiX druckt sieben Stellen, das ist die Auflösung des Vergleichs. Es
rechnet dabei mit einem Thread: Sein Gleichungslöser SPOOLES liefert mit
mehreren Threads bei derselben Eingabe Ergebnisse, die sich von Lauf zu Lauf
in der vierten Stelle unterscheiden.

```sh
./dev run cargo build --release --package bjc-fem --example same_mesh
python3 tools/fem_reference/same_mesh.py tools/fem_reference/cases/same-mesh-light.bjc ends=5000
python3 tools/fem_reference/same_mesh.py samples/bolt-row.bjc
python3 tools/fem_reference/same_mesh.py samples/flange-circle.bjc
```

| Modell | Inhalt |
| --- | --- |
| `1-body` | erster Körper, Unterseite gehalten, an jedem Knoten der Oberseite eine eigene Kraft |
| `2-coupled` | derselbe Körper, Oberseite starr an einen Bezugspunkt mit Kraft und Moment gekoppelt |
| `3-preload`, `3-load` | Verbindung in Montage und Betrieb ohne Reibung, Schrauben nur mit Längssteifigkeit, Kontaktzustand aus dem Kern |
| `4-…` | dazu die ganze Steifigkeit der Schrauben: Biegung, Querkraft, Torsion |
| `5-…` | dazu die Reibung der Trennfuge mit der Reibungszahl der Projektdatei, haftende und gleitende Paare wie im Kern |
| `6-…` | Modell 4, aber CalculiX bestimmt den Kontaktzustand selbst |

| Bestandteil | Kern | CalculiX |
| --- | --- | --- |
| Elemente | Tetraeder mit zehn Knoten, vier Integrationspunkte | `C3D10` mit derselben Knotenfolge |
| Lager | Freiheitsgrad auf null gesetzt, an der gehaltenen Fläche auch in einem eigenen Achsensystem des Knotens | `*BOUNDARY`, mit `*TRANSFORM` je Knoten |
| starre Kopplung | Knoten folgen dem Bezugspunkt: Verschiebung plus Drehung × Hebelarm | zwei Knoten je Bezugspunkt für Verschiebung und Drehung, je gekoppeltem Knoten drei `*EQUATION` |
| verteilende Kopplung von Kopf und Mutter | Bezugspunkt folgt der gewichteten mittleren Bewegung des Rings (RBE3) | je Bezugspunkt sechs `*EQUATION` mit denselben Anteilen, der Bezugspunkt als abhängige Größe |
| Kontakt in der Trennfuge | Feder je Knotenpaar mit 2 · 10⁶ N/mm³ mal Paarfläche, nur für geschlossene Paare | `SPRING2` mit derselben Steifigkeit für die im Kern geschlossenen Paare; in Modell 6 ein `GAPUNI` je Paar mit derselben Steifigkeit |
| Reibung | Feder in der Ebene je geschlossenem Paar nach dem Gesetz der letzten Runde | `SPRING2` in x und z mit der Steifigkeit dieser Runde und dem festen Anteil der Schubspannung als Kräftepaar |
| Schraube | Kette aus Balken und Federn, verdichtet auf eine Steifigkeitsmatrix 12 × 12 zwischen den Bezugspunkten | je gekoppeltem Freiheitsgradpaar ein `SPRING2` mit −K_ab, je Freiheitsgrad ein `SPRING1` mit der Zeilensumme; die Summe ist die Matrix |
| Vorspannkraft | Kräftepaar an den Bezugspunkten; in der Laststufe zusätzlich die Endkräfte, die die Schraube im Zustand der Montage spannungsfrei halten | `*CLOAD` mit denselben Werten |

Verglichen werden die Verschiebungen aller Knoten, die Normalkraft und das
größere Endbiegemoment jeder Schraube in der Laststufe sowie der
Kontaktzustand: `state_differs` zählt die Paare, deren Spalt in der Lösung
von CalculiX das falsche Vorzeichen für ihren Zustand im Kern hat. Mit
Reibung prüft das Werkzeug zusätzlich das Coulombsche Gesetz an beiden
Lösungen: `coulomb_stick` ist der größte Überschuss der Schubspannung über
die Grenze μ · p unter den haftenden Paaren, `coulomb_slide` die größte
Abweichung von dieser Grenze unter den gleitenden, beide bezogen auf die
Grenze beim mittleren Druck.

Ergebnisse auf dem leichten Netz (Kantenlänge ein Sechstel der größten
Ausdehnung, 16 Ecken je Bohrungskreis). Die Einzelschraube sind zwei runde
Platten 30/11 × 10 mit einer Durchsteckschraube M10 und 5 kN an Kopf und
Mutter; die Schraubenreihe hat vier Schrauben M12 in einer
Einschraubverbindung, der Flansch acht Schrauben M6 auf dem Lochkreis 180
unter 2400 N·m.

| Fall | Knoten | Paare | Verschiebungen, Modell 1 bis 5, größte Differenz bezogen | Biegemoment, Modell 4 und 5, größte Differenz bezogen | Normalkraft, Modell 3 bis 5, größte Differenz |
| --- | --- | --- | --- | --- | --- |
| Einzelschraube | 2 520 | 252 | 4,3 · 10⁻⁷ | 6,9 · 10⁻⁸ | 0,0002 N |
| Schraubenreihe | 7 885 | 751 | 4,7 · 10⁻⁷ | 4,1 · 10⁻⁷ | 0,0010 N |
| Flansch | 34 431 | 2 731 | 3,1 · 10⁻⁷ | 4,1 · 10⁻⁷ | 0,0008 N |

Alle Differenzen liegen in der letzten gedruckten Stelle. Bei
Einzelschraube und Schraubenreihe erfüllt der Kontaktzustand des Kerns die
einseitige Bedingung in der Lösung von CalculiX an jedem Paar. Beim Flansch
haben bis zu 10 der 2 731 Paare das falsche Vorzeichen; unter Last bleiben
dort 1 bis 2 Paare offen, die öfter als dreimal gewechselt haben.

Das Coulombsche Gesetz ist an beiden Lösungen gleich gut erfüllt, die Werte
von Kern und CalculiX stimmen in drei bis vier Stellen überein. Bei der
Einzelschraube liegen haftende Paare höchstens 0,029 über der Grenze und
gleitende höchstens 2,3 · 10⁻⁴ neben ihr, bezogen auf die Grenze beim
mittleren Druck; bei der Schraubenreihe sind es höchstens 0,0053 und 0,040.
Beim Flansch liegen einzelne haftende Paare bis zum 3,98-fachen der Grenze
beim mittleren Druck darüber und gleitende bis zum 1,34-fachen daneben: Die
Runden des Kerns enden dort, sobald die berichteten Werte sich nicht mehr
ändern, während einzelne Paare ihr Gesetz noch nicht erreicht haben.

In Modell 6 bestimmt CalculiX den Kontaktzustand selbst und findet bei
Einzelschraube und Schraubenreihe denselben wie der Kern. CalculiX iteriert
`GAPUNI` nur in einem Schritt mit geometrischer Nichtlinearität (`NLGEOM`);
ohne sie löst es den Schritt in einem linearen Durchgang mit der halben
Steifigkeit, die die geglättete Kennlinie am Nullpunkt hat. Die verbleibende Differenz ist der Einfluss der
Nichtlinearität: Verschiebungen 1,4 · 10⁻³ bis 2,0 · 10⁻³ bei der
Einzelschraube und 3,5 · 10⁻⁴ bis 3,6 · 10⁻⁴ bei der Schraubenreihe,
Biegemoment 1,3 % und 0,08 %. Beim Flansch haben in der Laststufe 9 Paare
im Zustand des Kerns das falsche Vorzeichen; die Verschiebungen weichen um
1,3 · 10⁻³ (Last) und 2,5 · 10⁻³ (Vorspannung) ab, das Biegemoment um 0,27 %
und die Normalkraft um bis zu 3,5 N.

## Dasselbe Volumenmodell in Code_Aster

`tools/fem_reference/aster_run.py` übersetzt das Deck eines gerechneten
Vergleichsfalls (`job.inp`) nach Code_Aster und rechnet es im
Container-Abbild von Code_Aster mit denselben Elementen, Federn, Gleichungen
und Lasten. Die Schnittgrößen bildet Code_Aster aus den inneren Kräften der
Elemente auf einer Seite des Schnitts, wie `exact.py`. Für den Kontakt gibt
es mehrere Formulierungen (`aster_contact.py`): Strafterm mit den Steigungen
des CalculiX-Decks an den Knoten oder an den Gaußpunkten, Strafterm mit
selbst eingestellter Steigung, diskrete Formulierung, Lagrange-Multiplikatoren,
reibungsfrei und verklebt. Der Kontakt wirkt wie bei CalculiX ohne
geometrische Nichtlinearität auf die Ausgangslage, und die Reibung beginnt
haftend.

```sh
python3 tools/fem_reference/aster_run.py dist/valid/ref/<Fall> dist/aster/<Fall>-smooth smooth
```

An einer Flanschverbindung mit acht Schrauben (grobes Netz) löst Code_Aster den
Fall verklebt und reibungsfrei. Reibungsfrei stimmt es mit CalculiX auf
demselben Netz ohne Reibung in der Schraubenkraft auf 0,5 % und in den
größeren Werten von M_SA auf 1 bis 7 % überein; F_SA weicht um 50 bis 70 N
ab. Mit Reibung (μ = 0,1) konvergiert der Vorspannschritt; im Lastschritt
wechseln einzelne Punkte zwischen Haften und Gleiten, und das Newton-Verfahren
erreicht kein Gleichgewicht.
