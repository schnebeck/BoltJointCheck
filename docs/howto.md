# BoltJointCheck anwenden: Schritt für Schritt zu einem belastbaren Ergebnis

*English version: [howto.en.md](howto.en.md)*

Ein Nachweis ist so gut wie die Verbindung, die er beschreibt. BoltJointCheck rechnet
jede Eingabe durch, auch eine, die nicht zur Wirklichkeit passt. Belastbar
ist ein Ergebnis erst, wenn vier Dinge zusammenkommen:

1. Die Eingaben beschreiben die Verbindung so, wie sie gebaut, angezogen und
   belastet wird.
2. Die Lastverteilung passt zur Steifigkeit der Bauteile.
3. Alle Nachweise sind erfüllt, und keine Warnung bleibt ungeklärt.
4. Ein zweiter Rechenweg bestätigt das Ergebnis.

Diese Anleitung geht die vier Punkte an drei Beispielen durch. Alle drei
stecken im Programm und lassen sich über **Datei → Beispiele** laden; die
Projektdateien liegen auch im Ordner `samples/`. Die Zahlen unten hat
Version 2.10.0 mit diesen Dateien gerechnet.

## Der Ablauf in Kürze

1. **Eingeben**, von oben nach unten: Körper, Werkstoffe der Körper,
   Schrauben und Lochbilder, Verbindung, Lasten, Krafteinleitung und
   Klemmkraft, Berechnungen. Jede Tabelle erklärt sich in dem Text darüber,
   jedes Feld im Tooltip.
2. **Prüfen und berechnen** mit dem Knopf unter der 3D-Ansicht. Befunde
   stehen unter der Tabelle, die sie betreffen, und nennen die Abhilfe.
   Fehler sperren die Berechnung, Hinweise nicht; auch Hinweise lesen.
3. **Ergebnis lesen**: Über den Ergebnissen steht grün „Nachweis erfüllt“
   oder rot „Nachweis nicht erfüllt“ mit den Prüfungen, die nicht bestehen.
   Gelb markierte Zeilen sind erfüllt, aber mit weniger Reserve als
   gefordert.
4. **Gegenrechnen**: die Lastverteilung mit dem zweiten Verfahren, die
   FE-Rechnung mit der zweiten Netzstufe.
5. **Protokoll** mit dem Knopf **PDF-Protokoll** über den Ergebnissen oder im Menü **Datei**. Die erste
   Seite ist zum Unterschreiben gedacht; ihr Schriftfeld füllen
   **Angaben zum Projekt** oben in der Eingabe und die Angaben zum
   Bearbeiter in den Einstellungen. Die
   Fußzeile nennt Programmversion und Stand; damit lässt sich jedes
   Protokoll später nachrechnen.

## Die Eingaben, die das Ergebnis tragen

Die meisten Felder sind Maße, die auf der Zeichnung stehen. Einige Werte
stehen dort nicht, bestimmen das Ergebnis aber stärker als jedes Maß. Sie
verdienen eine eigene Quelle: eine Angabe des Herstellers, eine Messung oder
die Tabellen von VDI 2230 Blatt 1.

| Eingabe | Wo | Warum sie zählt |
| --- | --- | --- |
| Reibungszahlen im Gewinde μ_G und unter dem Kopf μ_K | Schraube, „Weitere Angaben“ | Die kleinste Reibungszahl bestimmt die zulässige Montagevorspannkraft F_Mzul und das Anziehdrehmoment. Wer eine zu große Reibungszahl einträgt, zieht die Schraube in Wirklichkeit über F_Mzul an. |
| Anziehfaktor α_A | Schraube, „Weitere Angaben“ | Die Streuung des Anziehverfahrens. Wählen Sie das Verfahren, dann trägt das Programm den vorsichtigen Richtwert ein. Die kleinste Vorspannkraft im Betrieb ist F_Mzul/α_A − F_Z; ein zu kleines α_A täuscht Klemmkraft vor, die nicht da ist. |
| Setzbetrag f_Z | Schraube, „Weitere Angaben“, mit dem Richtwert nach Tabelle 5 | Der Vorspannkraftverlust durch Setzen F_Z hängt an jeder Fuge und Auflage. Eine Scheibe zählt als weitere Fuge. |
| Reibungszahl in der Trennfuge μ_Tmin | Verbindung | Sie allein entscheidet, wie viel Querkraft und Torsionsmoment die Fuge durch Reibung trägt. Den kleinsten zu erwartenden Wert eintragen, nicht den mittleren. |
| Erforderliche Sicherheit gegen Gleiten S_G,erf | Verbindung | Üblich ist 1,2 bei ruhender und 1,8 bei wechselnder Querkraft. Darunter erscheint eine Warnung. |
| Lastverhältnis Unterlast zu Oberlast | Verbindung | 1: ruhend; 0: die Last schwillt von null bis zum Höchstwert; −1: sie wechselt die Richtung bei gleicher Größe. Das bestimmt die Dauerhaltbarkeit (R9). Bei negativem Verhältnis zählt für jede Schraube der ungünstigere Lastzustand. |
| Geforderte Klemmkraft F_KP | Krafteinleitung und Klemmkraft | Was die Verbindung zusätzlich halten muss, etwa zum Dichten. |
| Krafteinleitungsfaktor n | Krafteinleitung und Klemmkraft | Wo die Last in die Platten eintritt. Ohne Vorgabe rechnet der Nachweis die Schraubenzusatzkraft mit n = 1 und die Klemmkraft mit n = 0: beides liegt auf der sicheren Seite, oft weit. Tabelle 2 von Blatt 1 ist genauer, braucht aber den Verbindungstyp. |
| Angriffspunkt der Lasten | Lasten | Die Höhe y über der Trennfuge macht aus einer Querkraft ein Biegemoment. Ein falsch gesetzter Punkt verschiebt die Kräfte aller Schrauben. |
| Grenzflächenpressung p_G | Werkstoffe der Körper | Unter Kopf und Mutter; bei weichen Werkstoffen oft der knappste Nachweis (R10). |
| Festigkeit im Betrieb p_G,T, R_m,T, τ_B,T, R_p0,2/T | Werkstoffe der Körper, erscheint über 35 °C | VDI 2230 nennt keine Warmwerte. Ohne belegten Wert bleibt der Nachweis offen; das Ergebnis sagt, was der Werkstoff mindestens leisten muss. Damit lässt sich gezielt beim Hersteller fragen. |

## Beispiel 1: Ein Schraubenfeld unter schräger Kraft

Beispiel „Schraubenfeld mit vier Schrauben M12“, Datei
`samples/bolt-pattern.bjc`: zwei Stahlplatten, 20 und 15 mm dick, mit vier
Schrauben M12 auf einem Rechteck von 80 × 150 mm. Die Kraft L1 zieht mit
8 kN längs der Schrauben und schiebt mit 3 kN quer; sie greift 60 mm über
der Trennfuge und 120 mm neben der Feldmitte an. Die Querkraft dreht das
Feld also zusätzlich um die Mitte.

**Schritt 1: Starrkörpermechanik.** Das Beispiel laden und
**Verbindung prüfen und berechnen**. Die Tabelle „Kräfte je Schraube“ zeigt,
wie die Last sich verteilt: S2 trägt 6 325 N Axialkraft, S3 4 075 N, S1 und
S4 werden zusammengedrückt. Quer tragen die beiden Schrauben auf der Seite
der Last je 1 756 N, die anderen je 531 N. Der Einschraubennachweis der
höchstbelasteten Schraube ist erfüllt, alle 8 Prüfungen bestehen. Am
knappsten sind die Montagevorspannkraft (R7: F_Mzul/F_Mmax = 1,26), die
Flächenpressung (S_p = 1,19) und das Fließen im Betrieb (S_F = 1,15). Die
kleinste Sicherheit gegen Gleiten S_G = 1,48 liegt an S2, über
S_G,erf = 1,2.

An diesem Punkt ist der Nachweis formal fertig. Belastbar ist er noch
nicht, denn die Starrkörpermechanik setzt starre Platten voraus. Ob 15 und
20 mm Stahl dafür steif genug sind, sagt sie selbst nicht.

**Schritt 2: FE-Rechnung, grobes Netz.** Unter **Berechnungen** die
„Lastverteilung mit Finiten Elementen“ wählen. Der Abschnitt
**Finite Elemente** öffnet sich mit der Netzstufe „grob“; dann erneut
berechnen. Nach wenigen Sekunden steht der Nachweis mit den Kräften des
Modells da. Zu den 8 Prüfungen kommt eine neunte, die Fläche der Trennfuge,
die erst die Last öffnet; alle 9 sind erfüllt. Die Tabelle
„Vergleich mit der Starrkörpermechanik“ legt beide Verfahren nebeneinander:

| Schraube | F_A FE | F_A starr | F_Q FE | F_Q starr | S_G FE | S_G starr |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| S2 | 7 048 N | 6 325 N | 1 729 N | 1 756 N | 1,50 | 1,48 |
| S3 | 4 264 N | 4 075 N | 1 965 N | 1 756 N | 1,32 | 1,67 |

Die höchstbelastete Schraube trägt im Modell 11 % mehr Axialkraft. Die
Querkraft verteilt sich anders: S3 trägt 12 % mehr, S2 2 % weniger als
starr. Damit wandert die
kleinste Sicherheit gegen Gleiten von S2 nach S3 und sinkt von 1,48 auf
1,32. Sie bleibt über 1,2.

An S1 steht in der Zeile ΔX/|X_starr| unter F_A ein Strich. Starr ergeben dort die
Anteile 2000 N, −3200 N und 1125 N zusammen nur −75 N, aus FE sind es
−478 N. Als Prozentzahl wären das über 500 %, obwohl die Differenz von
403 N nur 6 % der größten Axialkraft ist. Die Tabelle „Lastanteile der
Axialkraft F_A“ vergleicht deshalb Anteil für Anteil: Der gleichmäßige
Anteil von 2000 N stimmt überein, beide Kippanteile sind im Modell 14 %
größer, und es bleibt ein Rest von 107 N, den eine starre Platte nicht
kennt.

Die Zusatzkraft F_SA der Schraube liegt im Modell weit unter Φ_n · F_A des
Nachweises, und die Sicherheit gegen Dauerbruch steigt entsprechend.
Ursache ist der Krafteinleitungsfaktor: Ohne Vorgabe rechnet der Nachweis
mit n = 1, die Last greift also unter dem Kopf an. Im Modell greift sie an
der Plattenoberseite an und fließt zum größten Teil über die Platten ab.
Diesen Gewinn nimmt man erst mit, wenn n für die echte Konstruktion
begründet ist; bis dahin gilt der vorsichtigere Wert der Starrkörpermechanik.

**Schritt 3: dasselbe mit feinem Netz.** Netzstufe „fein“ und erneut
rechnen. Mit 28 701 statt 22 152 Knoten ändert sich die Axialkraft von S2
um 1 %, die von S3 um 3 %, S_G von 1,318 auf 1,316. Die Lastverteilung
hängt also kaum am Netz.

**Was belastbar ist.** Beide Verfahren bestehen, und das feine Netz
bestätigt das grobe. Für das Protokoll gilt: Die Verbindung hält gegen
Gleiten mit S_G = 1,32 aus dem Modell, weniger als die 1,48 der
Starrkörpermechanik. Ein Nachweis allein nach Starrkörpermechanik hätte
die Gleitreserve hier um gut 10 % überschätzt. Bei einer Forderung von
S_G,erf = 1,4 bestünde die Verbindung starr gerechnet, mit dem Modell
nicht.

**Geht es auch kleiner?** „Schraube auslegen …“ unter den Lochbildern
rechnet dieselbe Verbindung mit allen Größen und Klassen. In 8.8 ist M12 die
kleinste Schraube, die besteht; in 10.9 genügt M10, mit einer kleinsten
Reserve von 16,1 %. Eine größere Schraube ist nicht immer besser: M12 in 10.9
fällt durch, weil ihre höhere Vorspannkraft die Platten unter dem Kopf mit
mehr als p_G drückt (R10). Der Vergleich rechnet mit der
Starrkörpermechanik; nach dem Übernehmen gehört die FE-Rechnung aus Schritt 2
wiederholt.

## Beispiel 2: Ein Drehmoment, das nur die Reibung trägt

Beispiel „VDI 2230 Blatt 1, Beispiel B3“, Datei
`samples/vdi-2230-1-b3.bjc`: ein Schwungrad, mit einer hohlen
Zentralschraube M27×2 an die Kurbelwelle geschraubt. Das Drehmoment
M_Y = 110 N·m geht allein über die Reibung der Trennfuge. Die Richtlinie
rechnet das Beispiel vor; damit lässt sich prüfen, ob die Eingabe stimmt,
bevor man ihr bei einer eigenen Verbindung vertraut.

**Schritt 1: Starrkörpermechanik.** Laden und berechnen. Alle 5 Prüfungen
bestehen. Die Klemmkraft gegen Gleiten F_KQerf = 56,41 kN und S_G = 1,31
stimmen mit der Richtlinie überein. Der Reibradius r_a = 19,5 mm, mit dem
Blatt 1 das Drehmoment in eine Querkraft umrechnet, steht bei den
Eingaben.

Wer eine eigene Verbindung dieser Art rechnet, sollte genau diesen Abgleich
zuerst machen: ein Beispiel der Richtlinie mit bekanntem Ergebnis, das der
eigenen Verbindung ähnelt, nachrechnen und die Zahlen vergleichen. Stimmt
es, sind Bedienung und Begriffe verstanden.

**Schritt 2: FE-Rechnung.** Unter **Berechnungen** die Lastverteilung mit
Finiten Elementen wählen und berechnen. Das Modell gibt das Drehmoment
nicht über einen angenommenen Reibradius weiter, sondern über die Pressung,
die sich unter der Schraube einstellt. Die Trennfuge trägt 105,4 N·m, die
Schraube selbst 4,5 N·m als Torsion. In der Spalte S_G der
Schraubentabelle und in R12 steht:

| | F_KQ | S_G |
| --- | ---: | ---: |
| VDI 2230 Blatt 1 | 56,41 kN | 1,31 |
| FE, grobes Netz | 56,59 kN | 1,31 |
| FE, feines Netz | 56,83 kN | 1,30 |

Die Pressung liegt im Modell etwas weiter innen, als r_a annimmt; das
kostet wenig Reibmoment. Grobes und feines Netz liegen beide innerhalb von
1 % an der Richtlinie.

**Was belastbar ist.** Zwei unabhängige Wege kommen auf dieselbe Reserve
gegen Durchrutschen, auf 2 % genau. Weichen sie bei einer eigenen
Verbindung deutlich voneinander ab, ist das ein Grund, die Eingaben zu
prüfen, bevor man einem der beiden Werte folgt: Durchmesser der Auflage,
Fasen und Bohrungen bestimmen, wo die Pressung liegt.

## Beispiel 3: Ein Flansch unter Biegung, zwei Rechenwege im Vergleich

Beispiel „Flanschdeckel mit Kreismuster 8 × M6 und Rohr unter
Biegemoment“, Datei `samples/flange-circle.bjc`: ein Stahlflansch, 22 mm
dick, am Ende eines Rohrs, mit acht Schrauben M6 an einen Blindflansch aus
Aluminium, 24 mm dick, geschraubt. Das Rohr biegt den Flansch mit
2,4 kN·m.

**Schritt 1: Starrkörpermechanik.** Laden und berechnen. Die Last verteilt
sich linear über den Lochkreis: S-1 trägt 6 667 N, S-5 auf der Gegenseite
wird mit demselben Betrag gedrückt, S-3 und S-7 auf der neutralen Achse
tragen nichts. Alle 5 Prüfungen bestehen. Am knappsten sind das Fließen im
Betrieb (S_F = 1,08) und die Flächenpressung auf dem Aluminium
(S_p = 1,19). Querkraft gibt es keine; R12 entfällt deshalb.

**Schritt 2: FE-Rechnung, grob und fein.** Der Abschnitt
**Finite Elemente** des Beispiels hält den Blindflansch an seinem Rand und
leitet das Moment am Rohrende ein. Das ist die Stelle, an der man die
Ersatzgrößen der eigenen Konstruktion wählt: Wo sitzt das Bauteil wirklich
fest, wo kommt die Last wirklich herein?

| Größe | starr | FE grob | FE fein |
| --- | ---: | ---: | ---: |
| F_A an S-1 | 6 667 N | 4 257 N | 4 333 N |
| F_A an S-3 | 0 N | 1 365 N | 1 406 N |
| Plattennachgiebigkeit δ_P (Blatt 1: 1,423) | | 1,906 | 1,829 · 10⁻⁶ mm/N |
| Abgehobener Flächenanteil unter Last | | 53 % | 53 % |
| Sicherheit gegen Fließen S_F | 1,08 | 1,13 | 1,13 |

Die Flansche verformen sich: Der Lochkreis bleibt nicht eben, und die
Schrauben an der Zugseite tragen rund ein Drittel weniger als bei starren
Flanschen. Die Schrauben auf der neutralen Achse tragen dafür mit. Die
Starrkörpermechanik liegt hier also auf der sicheren Seite. Der
abgehobene Anteil der Trennfuge ist groß, weil zwischen den Schrauben schon
unter Vorspannkraft rund ein Drittel offen ist: Die Pressung reicht dort
nicht hin. Weitere 30 % der Fläche aber öffnet erst
die Last, während sie auf der Druckseite rund 10 % schließt. Deshalb steht das
Urteil hier auf Gelb, obwohl alle Sicherheiten reichen: „Trennfuge hebt
unter Last teilweise ab“. Die Restklemmkraft bleibt an jeder Schraube
positiv, mit dem kleinsten Wert 5,9 kN an S-1; die Schrauben halten die
Flansche also zusammen. Ob die offene Fläche stört, hängt von der Aufgabe
ab: Eine Dichtung an dieser Stelle würde undicht.

Vom groben zum feinen Netz ändert sich die Kraft der höchstbelasteten
Schraube S-1 um 2 %, die der kleiner belasteten um bis zu 5 %. Die
Plattennachgiebigkeit des Modells ändert sich um 4 % und liegt 29 bis 34 %
über dem Wert nach Blatt 1. Das Modell misst sie an frei liegenden Platten
mit verteilender Kopplung und zählt bei dieser Einschraubverbindung die
Verformung des Grundkörpers um das eingeschraubte Gewinde zu den Platten;
Blatt 1 rechnet sie mit l_M der Schraube zu, und die Schraube des Modells
lässt l_M dafür weg. Vergleichbar ist deshalb die Summe δ_S + δ_P. Das ist
der Punkt, den man vor dem Protokoll klärt: Nachgiebigere Platten geben der
Schraube einen größeren Anteil der Last. Hier bleibt die Zusatzkraft der
Schraube trotzdem klein, 242 N im Modell gegen 1 476 N im Nachweis nach
Starrkörpermechanik mit n = 1.

**Was belastbar ist.** Die Schrauben bestehen auf beiden Wegen, und das
Modell bestätigt, dass die Starrkörpermechanik ihre Kräfte nicht
unterschätzt. Das teilweise Abheben zeigt nur die FE-Rechnung. Ins
Protokoll gehört deshalb sie, mit der Starrkörpermechanik als Gegenprobe
und einem Satz dazu, warum das Abheben hier hingenommen wird. Wäre es umgekehrt gekommen, hätten also die Schrauben im
Modell mehr getragen als starr, dann gälte der Nachweis mit den
Modellkräften.

## Varianten über Nacht vergleichen

Welche Dicke, welcher Lochkreis? Geht es um einen einzigen Wert, genügt eine
Variantenreihe:

1. Die Verbindung eingeben, prüfen und speichern.
2. **Variantenreihe** öffnen, unter „Änderung“ den Wert wählen, dann Bereich und
   Schritt festlegen. Die Kurve der Modellrechnung erscheint sofort und zeigt, wo
   sich eine genauere Rechnung lohnt.
3. Den Bereich darauf eingrenzen, **FEM-Stapelberechnung** ankreuzen und
   **Zum Stapel hinzufügen** wählen.
4. In der Stapelberechnung **Start** drücken und das Programm geöffnet lassen.
5. Am Morgen eine Zeile der Reihe anklicken und **Variantenreihe** wählen: Die
   Kurve zeigt nun die FE-Ergebnisse.

Unterscheiden sich die Varianten in mehreren Werten, kommen sie einzeln in den
Stapel: Eingabe ändern, **Datei → Zum Stapel hinzufügen** wählen und die Datei
nach dem benennen, was die Variante ausmacht. Steht in der Tabelle
„Eingabefehler“, zeigt der Zeiger darauf den Grund. Nach der Rechnung stehen die
Varianten oben, die nicht genügen, mit der Prüfung, an der es liegt.

Für einen ersten Überblick reicht das grobe Netz. Mit dem feinen rechnet man
danach die Varianten, die in die engere Wahl kommen.

## Vor dem Protokoll

- Keine roten Zeilen; jede gelbe Zeile verstanden und entweder behoben
  oder bewusst hingenommen.
- Reibungszahlen, α_A und f_Z haben eine Quelle.
- Die Lastverteilung passt: Bei steifen Bauteilen genügt die
  Starrkörpermechanik; bei dünnen Flanschen, weichen Werkstoffen, Abheben
  oder Schrauben, die stark unterschiedlich belastet werden, ergänzt die
  FE-Rechnung sie.
- Wenn die FE-Rechnung lief: Netzstufe grob und fein verglichen, und die
  Nachgiebigkeiten im Modell mit denen nach Blatt 1 verglichen. Bei den
  Platten liegt das Modell bei Durchsteckschrauben etwa 10 bis 20 % über
  Blatt 1, bei Einschraubverbindungen oft deutlich mehr, weil es die
  Verformung um das eingeschraubte Gewinde mitzählt; dafür fehlt der
  Schraube des Modells dort l_M, und die Summe δ_S + δ_P liegt nahe an
  Blatt 1. Die Zusatzkraft der Schraube hängt daran;
  der Nachweis nach Starrkörpermechanik rechnet mit Blatt 1.
- Kommen die Schraubenkräfte allein aus der FE-Rechnung: das Kapitel
  „Absicherung der FE-Rechnung“ gelesen. Das Programm prüft dort das
  Kräftegleichgewicht, rechnet mit der anderen Netzstufe nach und löst
  einen vereinfachten Fall, den auch Blatt 1 beschreibt. Das Protokoll erst
  ausgeben, wenn diese Rechnungen fertig sind. Hält ein Beleg nicht oder
  fehlt er, bleibt das Urteil gelb und das Modell braucht eine Absicherung
  auf anderem Weg. Kritische Verbindungen gehören in den Versuch.
- Die Hinweise unter den Ergebnissen gelesen: Sie nennen jede Annahme, mit
  der das Ergebnis gerechnet ist.

## Grenzen

BoltJointCheck rechnet elastisch und für kleine Verformungen. VDI 2230
Blatt 2, Abschnitt 7, lässt die FE-Rechnung auch dort zu, wo das
Rechenmodell von Blatt 1 endet, etwa nach dem Beginn des Abhebens. Das
Programm weist die Schraube dann mit den Kräften der FE-Rechnung nach. Eine
Gegenprobe nach Blatt 1 gibt es dort nicht; an ihre Stelle treten die Belege
aus dem Kapitel „Absicherung der FE-Rechnung“. Öffnet die Last mehr als 2 %
der Trennfuge, bleibt das Urteil trotzdem gelb. Was die einzelnen
Verfahren abbilden und was nicht, steht unter
[Berechnungen](calculations.md).
