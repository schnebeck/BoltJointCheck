# Eingaben und Bedienung

*English version: [input.en.md](input.en.md)*

## Fenster

![Kreisflansch mit acht Schrauben unter Biegung: links die Eingabetabellen, rechts die 3D-Ansicht mit den Axialkräften der Schrauben und darunter die Ergebnisse](screenshots/flange-circle.png)

Links stehen die Eingaben: Körper, Werkstoffe, Schrauben und Lasten, jede
Tabelle mit einem Satz dazu, was sie braucht. „Mehr anzeigen“ oder das
kleine (i) neben der Überschrift öffnet die ganze Erklärung. Die Leiste
darüber führt vom Körper bis zur Berechnung; ein Schritt mit Fehlern oder
Hinweisen trägt deren Farbe und Anzahl, ein Klick springt dorthin. Rechts zeichnet das Programm die Verbindung mit. Nach
„Verbindung prüfen und berechnen“ unter der Grafik färbt es die Schrauben
nach ihrer axialen Betriebskraft F_A und listet darunter die Ergebnisse.
Über ihnen steht grün „Nachweis erfüllt“ oder rot „Nachweis nicht erfüllt“ mit den
Prüfungen, die nicht bestehen; in den Tabellen sind „erfüllt“ und „nicht
erfüllt“ ebenso gefärbt. Direkt darunter folgt die Übersicht aller Nachweise
mit Wert, gefordertem Wert und Reserve, danach die Tabellen der einzelnen
Rechnungen. Das Bild zeigt das Beispiel
`flange-circle.bjc`: Das Biegemoment zieht die Schrauben auf der einen
Seite und entlastet die gegenüberliegenden.

![Zwei Platten mit vier Schrauben unter einer schrägen, außermittigen Kraft](screenshots/bolt-pattern.png)

Im Beispiel `bolt-pattern.bjc` greift eine schräge Kraft neben dem
Lochbild an. Die Ansicht zeigt den Lastpfeil, die Ergebnistabelle die Längs-
und Querkräfte jeder Schraube und die höchstbelasteten Schrauben.

![Verspannungsschaubild der Schraube M12: links die kleinste Vorspannkraft mit Restklemmkraft und erforderlicher Klemmkraft, rechts die größte mit der Schraubenkraft](screenshots/joint-diagram.png)

Unter den Ergebnissen steht für jeden Schraubentyp sein
Verspannungsschaubild, hier aus demselben Beispiel. Links ist die Schraube
so schwach angezogen, wie es im Betrieb vorkommen kann: Von F_Vmin = 23,6 kN
bleiben unter Last 17,3 kN Klemmkraft, und 11,7 kN sind nötig, damit nichts
gleitet. Rechts ist sie so stark angezogen, wie sie darf, und trägt mit der
Last 44,4 kN.

## Körper

Verspannte Teile als Rechteck, Scheibe oder Ring mit Lage und
Dicke. Der erste Körper liegt unter der Trennfuge (y = 0), die weiteren in
der Reihenfolge der Tabelle darüber. Die Pfeile am Zeilenende ordnen die
Körper um: Eine Zeile nach vorn heißt im Stapel eine Lage tiefer. Form,
Maße und Werkstoff wandern mit dem Körper, Rückgängig nimmt den Schritt
zurück. Was an der Lage im Stapel hängt, gilt danach für den Körper, der
dort liegt: Bei der Einschraubverbindung trägt der Körper das
Innengewinde, der nun der erste ist, mit seiner Dicke als größter
Einschraubtiefe und seiner Zug- und Scherfestigkeit im Nachweis der
Einschraubtiefe; der Kopf liegt auf dem letzten Körper auf und wird mit
dessen Grenzflächenpressung geprüft, eine Senkung sitzt in ihm. Die
Trennfuge y = 0 liegt über dem ersten Körper; Lasten behalten ihre Höhe
über ihr. In der FE-Rechnung folgt eine ausdrücklich gewählte gehaltene
oder belastete Fläche ihrem Körper; ohne Wahl bleiben es die Unterseite
des ersten und die Oberseite des letzten Körpers.

### Anschlusskonstruktion

Der erste und der letzte Körper können eine **Anschlusskonstruktion**
tragen, etwa ein Rohr unter einem Flansch: das Häkchen in der Spalte
„Anschluss“ schaltet sie ein, ihre Maße stehen in einer eigenen Tabelle
unter den Körpern. Sie hat die Form ihres Körpers (Rechteck a × b, bei
Scheibe und Ring ein Kreis mit dem Außendurchmesser a), eine Mitte x, z,
eine Höhe und wahlweise eine Wanddicke; ohne Wand ist sie voll. Sie steht
unter dem ersten Körper nach unten, über dem letzten nach oben, aus dem
Werkstoff ihres Körpers, ganz auf dessen Fläche und lässt Bohrungen und
Auflageringe frei. Die Prüfung meldet eine Konstruktion an einem mittleren
Körper, über den Umriss oder in die Bohrung ragend, über einer Schraube,
mit zu dicker Wand oder ohne Höhe; jede dieser Meldungen hält nur die
FE-Rechnung an. Die FE-Rechnung und die 3D-Ansicht berücksichtigen
die Konstruktion; die Starrkörpermechanik rechnet ohne sie, der
Einschraubennachweis nimmt bei exzentrischer Verspannung auf einem
Lochkreis die Mitte der Wand einer runden hohlen Konstruktion als Linie
der Last.

### Ringnut

Jeder Körper außer dem letzten kann in seiner Oberseite, also in der
Trennfuge zum Körper darüber, eine **Ringnut** für einen O-Ring tragen:
das Häkchen in der Spalte „Ringnut“ schaltet sie ein, Durchmesser der
Nutmitte, Breite, Tiefe und die O-Ring-Kraft je Millimeter Nutmitte
stehen in einer eigenen Tabelle. Die Nut ist ein Kreisring mit flachem
Grund und senkrechten Wänden, mittig zum Umriss ihres Körpers;
voreingestellt sind der halbe kleinere Körperdurchmesser (beim Ring die
Mitte zwischen Bohrung und Rand), 4,8 mm Breite und 2,7 mm Tiefe,
höchstens die halbe Körperdicke, und keine O-Ring-Kraft. Die Prüfung
meldet eine negative O-Ring-Kraft, eine Nut im letzten Körper, eine
Breite nicht unter dem Durchmesser, eine Tiefe nicht unter der
Körperdicke, eine Nut über den Rand eines der beiden Körper der
Trennfuge oder in die Bohrung eines Rings und eine Nut, die eine
Schraubenbohrung schneidet. Eine Verbindung mit Nut rechnet die
FE-Rechnung (siehe [FE-Rechnung im Programm](calculations.md#fe-rechnung-im-programm)); die 3D-Ansicht zeigt die
Nut im Körper.

### O-Ring

Das Häkchen in der Spalte „O-Ring“ legt einen **O-Ring nach DIN ISO 3601**
in die Nut. Ein Block unter der Nuttabelle fragt die Größe ab
(Größencode mit Innendurchmesser d_1 und Schnurstärke d_2, die 346
Größen der Flanschnuten aus DIN ISO 3601-2:2010-08, Tabelle 7), die
Seite des Drucks (von innen: der Ring liegt an der äußeren Nutwand d_7
an; von außen: an der inneren Wand d_8), das Medium (Flüssigkeit oder
Gas/Vakuum), die Nutmaße (nach Norm oder eigene) und die Kraft des
Rings (aus der Härte in Shore A, voreingestellt 70, oder eine eigene
feste Kraft je Länge). Nach Norm folgen Breite b_4 und Tiefe h aus
Tabelle 6 der DIN ISO 3601-2 und die Nutmitte aus d_7 − b_4 bzw.
d_8 + b_4; die Zellen der Nuttabelle zeigen sie gesperrt. Der Block nennt
die Nut nach Norm, die Verpressung beim Einbau C = (d_2 − h)/d_2 mit
ihrem Band aus Bild 8 d), die Füllung des Nutquerschnitts
(π/4 · d_2²)/(b · h) mit der Grenze 85 % aus Abschnitt 6.3 und die Kraft
des eingebauten Rings. Die DIN ISO 3601-2:2010-08 ist zurückgezogen; die
gültige ISO 3601-2:2025 lag nicht vor. Die Prüfung meldet einen
unbekannten Größencode, eine Härte außerhalb 30 bis 95 Shore A, eine
Verpressung unter oder über dem Band, eine Füllung über 85 % und eine
Anlagewand, die mehr als 1 % von d_7 bzw. d_8 abweicht, jeweils mit dem,
was zu ändern ist; mit den Nutmaßen der Norm treten nur die ersten
beiden auf. Prüfung und FE-Rechnung rechnen mit der Nennschnurstärke;
der Block nennt dazu die Verpressung über die Toleranz von d_2 nach
DIN ISO 3601-1:2026-07, Tabellen 2 bis 6 (± 0,08 bis ± 0,15 mm).

### Kraft des O-Rings

Die **Kraft des O-Rings** aus der Härte ist eine Annahme außerhalb von
VDI 2230 und der O-Ring-Normen: Kraft je Länge der Nutmitte nach Lindley,
F/L = E · d_2 · (1,25 C^1,5 + 50 C^6) (P. B. Lindley, Compression
characteristics of laterally-unrestrained rubber O-rings, J. Inst.
Rubber Ind. 1 (1967) 209–213), mit dem Elastizitätsmodul aus der Härte
nach Gent, E = 0,0981 (56 + 7,62336 S)/(0,137505 (254 − 2,54 S)) N/mm²
(A. N. Gent, Trans. Inst. Rubber Ind. 34 (1958) 46–57); 70 Shore A
ergeben E ≈ 5,5 N/mm². Die FE-Rechnung führt die Verpressung örtlich
nach: Jeder Knoten des oberen Körpers in der Nutöffnung gehört zum
nächsten Knoten des Nutgrunds im Grundriss, der Spalt zwischen beiden
ist die Nuttiefe plus der Unterschied ihrer Verschiebungen in y, und
der Knoten trägt die Kraft je Länge für diesen Spalt mal einem gleichen
Anteil der Nutlänge. Jeder Knoten des Nutgrunds trägt die Kraft je
Länge seines nächsten Knotens darüber, so skaliert, dass der Nutgrund
dieselbe Summe trägt wie die Gegenfläche. Die Kräfte wirken vom
Anziehen an; jede Kontaktrunde rechnet sie aus den Verschiebungen der
Runde davor neu, und ein Lastschritt endet erst, wenn sie sich um
weniger als 0,1 % ändern. Die feste Kraft je Länge wirkt ebenso, nur
unabhängig vom Spalt. Die Klemmkraft der Trennfuge unter
Vorspannkraft ist die Vorspannkraft weniger der O-Ring-Kraft. Das
Ergebnis zeigt je Nut die O-Ring-Kraft unter Vorspannkraft und unter
Last, gesamt und je mm Nutlänge, und mit einem O-Ring der Norm die
Verpressung beim Einbau, die kleinste Verpressung unter Last an der am
stärksten abgehobenen Stelle, die Untergrenze aus Bild 8 d) und ob der
Ring dort verpresst und über der Untergrenze bleibt. Eine Aussage zur
Dichtheit macht das Programm nicht.

## Werkstoffe der Körper

Jeder Körper mit eigenem Elastizitätsmodul E,
eigener Grenzflächenpressung p_G, Zugfestigkeit R_m, Scherfestigkeit τ_B
und 0,2-%-Dehngrenze R_p0,2 (bei Gusseisen GJL und GJS die
0,1-%-Dehngrenze nach Fußnote b der Tabelle), Wärmeausdehnungskoeffizient
α_T für 20 °C bis 100 °C und Temperatur des Körpers im Betrieb
(voreingestellt 20 °C, die Temperatur beim Anziehen).
„Übernehmen“ holt die Werte eines anderen Körpers oder die Richtwerte aus
VDI 2230 Blatt 1, Tabelle A9 (Stähle, Sintermetall, Nickelbasislegierungen,
Gusseisen und Aluminium-Knetlegierungen von Seite 122).
In der Projektdatei dürfen R_p0,2 und α_T eines Werkstoffs fehlen. Kennt
Tabelle A9 den Namen (Kurzname oder Werkstoffnummer, ohne Rücksicht auf
Leerzeichen und Groß- und Kleinschreibung), gelten ihre Werte; sonst
steht der Wert auf 0 (nicht bekannt), die Lochleibung des Körpers wird
nicht geprüft und bei einer Temperatur des Körpers außerhalb von 20 °C
ΔF_Vth nicht berechnet. Die Eingabeprüfung nennt beides als Hinweis.
Fehlt die Temperatur, gilt 20 °C. Tabelle A9 gilt nur bei
Raumtemperatur. Wird ein Körper im Betrieb wärmer als 35 °C, erscheinen
unter der Tabelle die **Werte der Körper im Betrieb**: die
Grenzflächenpressung p_G,T, beim Körper mit dem Innengewinde Zug- und
Scherfestigkeit, für die Lochleibung die Dehngrenze. Sie kommen vom
Nutzer, mit der Temperatur, bis zu der sie belegt sind, und mit ihrer
Quelle, die im Protokoll steht; nur R_p0,2/T von 1.4301, 1.4401, 1.4980
und 2.4952 kennt das Programm aus DIN EN 10269. Fehlt ein Wert, lautet das
Urteil „nicht nachgewiesen“, und die Zeile nennt, was der Werkstoff
mindestens leisten muss. Der Montagezustand rechnet immer mit den Werten
bei Raumtemperatur. Ein Anhaltswert für p_G,T, im Verhältnis der
Dehngrenzen verkleinert, hilft beim Einschätzen und geht in keine Rechnung
ein. Die Querkontraktionszahl ν geht nur
in die FE-Rechnung ein. Tabelle A9 nennt keine; die Tabelle des
Programms führt Stähle, Sintermetall und Nickelbasislegierungen mit 0,30
(Stahl, VDI 2230 Blatt 2:2014-12, 6.4.4 bei Gl. (47)), GJL mit 0,26
(DIN EN 1561), GJS mit 0,275 (DIN EN 1563), GJV mit 0,26 (DIN EN 16079)
und Aluminium-Knetlegierungen mit 0,30 (DIN EN 1999-1-1, 3.2.5). Fehlt ν
in der Projektdatei, gilt der Tabellenwert des Namens, sonst 0,30.

## Schrauben und Lochbilder

Jede Zeile ist eine Einzelschraube oder ein
Muster. Linear: erste Schraube, Anzahl, Abstand und Richtungswinkel.
Raster 2D: erste Schraube, Anzahl und Abstand längs x und längs z. Kreis:
Mittelpunkt, Anzahl, Lochkreisdurchmesser und Winkel der ersten Schraube. Der
**Lochbild-Assistent** legt ein Muster in einem eigenen Fenster an oder
bearbeitet eine Zeile („…“): Musterwahl, beschriftete Felder und eine
Draufsicht mit den Körpern, den übrigen Schrauben und den nummerierten
Schrauben des Musters. Die Schrauben
eines Musters heißen nach dem Muster mit laufender Nummer, zum Beispiel
S-1 bis S-8. Ein Muster ist eine Kurzschreibweise für seine Schrauben:
Das Programm berechnet daraus eine Liste aller Schrauben mit ihren
Achslagen x und z, und mit genau dieser Liste arbeiten alle Berechnungen,
die Prüfungen, die Ansichten und das Protokoll. Die Liste steht als
„Koordinaten der Schrauben“ unter der Tabelle und im Protokoll. Der
Assistent löst eine Zeile auf Wunsch in Einzelschrauben auf, die sich
danach einzeln ändern lassen. **Schraube auslegen** prüft die Verbindung
mit allen Normgrößen und Festigkeitsklassen einer Schraubenart, nennt je
Klasse die kleinste Schraube, die alle Prüfungen erfüllt, und stellt die
gewählte der vorhandenen Prüfung für Prüfung gegenüber. Bohrung, Kopf,
Mutter und Scheiben folgen dabei den Normen. Die Schraube wird so lang,
dass die Mutter voll im Gewinde sitzt; in einem Körper mit Innengewinde
bleibt das Verhältnis von Einschraubtiefe zu d, soweit er tief genug ist.
Körper, Lasten, Reibung und Anziehverfahren bleiben. Die Schraubenkräfte
stammen aus der Modellrechnung; wo sie nicht gilt, sagt es das Fenster.
Mit Häkchen in der Spalte „definiert“
steht die Schraube einer Zeile unter ihr; ohne Häkchen nutzt die Zeile
die Schraube der nächsten definierenden Zeile darüber und nennt sie
(„wie S1“), zeigt von ihr aber nichts weiter. Die erste Zeile
definiert ihre Schraube immer. Unter einer definierenden Zeile stehen
in einem Rahmen, der vom Häkchen ausgeht, Größe, Art (Sechskant nach DIN EN ISO 4014/4017, Zylinder nach
DIN EN ISO 4762, Senkkopf nach DIN EN ISO 10642), Festigkeitsklasse
oder Werkstoff und Länge l, dahinter „Normwerte übernehmen“; „Weitere
Angaben“ öffnet darunter Steigung, Senkung und die übrigen Werte. Jede
Änderung zeigt die 3D-Ansicht sofort. Die Senkung zeigt, wie der Kopf
im obersten Körper sitzt: keine Senkung (Kopf auf der Fläche),
zylindrische Senkung oder Kegelsenkung mit Senkkopf. Sie gehört zur
Schraube, Zeilen mit „wie S1“ haben dieselbe. Die Senkung startet mit
Tiefe 0,7 · d_W und Durchmesser 1,2 · d_W, die Kegelsenkung mit den
Maßen nach DIN EN ISO 10642 und DIN 74-1; ein Senkkopf, der die
Kegelsenkung verlässt, wird zum Sechskantkopf auf der Fläche mit dem
Auflagedurchmesser seiner Norm. Intern hält die Projektdatei die
Schrauben als Schraubentypen; die erste Zeile, die einen Typ nennt,
definiert ihn, und ein Typ, den keine Zeile mehr nennt, entfällt.

## Verbindung

Was für alle Verschraubungsstellen gilt: Verbindungsart
(Durchsteck- oder Einschraubverbindung), Reibungszahl der Trennfuge,
geforderte Sicherheit gegen Gleiten und Lastverhältnis. Die Anzahl der
Trennfugen, die mitfedernde Höhe h_F des gebetteten Biegebalkens und die
übrigen seltenen Angaben stehen aufklappbar darunter. Das Lastverhältnis reicht von 1 (ruhend) über 0
(schwellend) bis −1 (wechselnd). Unter 0 ziehen die Lasten in
Gegenrichtung auch an Schrauben, die sie in der eingetragenen Richtung
entlasten; jeder Nachweis nimmt je Schraube den ungünstigeren Zustand.
Die Querkraft zählt dabei immer mit ihrem größeren Wert; zwischen 0 und
−1 liegt das auf der sicheren Seite.

## Lasten

Kraft und Moment mit Angriffspunkt; y ist die Höhe über der
Trennfuge.

## Weitere Angaben zur Schraube

Aufklappbar unter jeder Zeile mit
eigener Schraube. Eine Schraube fasst Gewinde, Kopf, Bohrung, Mutter und
Scheiben zusammen. Die Felder sind in Gruppen geordnet: Anziehen und
Reibung, Maße und Sitz des Kopfs, Mutter und Scheiben, Temperatur,
außermittige Lage und Sonderfälle. Selten gebrauchte Gruppen sind
zugeklappt; enthält eine etwas, steht „verwendet“ an ihrem Titel. Je
Schraube:
- Anziehverfahren: Die Wahl aus zwölf Verfahren nach VDI 2230 Blatt 1,
  Tabelle A8, setzt den Anziehfaktor α_A auf das obere, vorsichtige Ende
  des Richtwerts und erklärt, wann das untere gilt. Der Wert lässt sich
  ändern; liegt er unter dem Richtwert, meldet das die Eingabeprüfung.
  Beim Drehmomentschlüssel mit geschätzter Reibung hängt der Richtwert
  von der Reibungszahl ab: 1,6 bis 2,0 ab μ = 0,08, darunter 1,7 bis 2,5.
  Streckgrenz- und drehwinkelgesteuertes Anziehen setzt α_A = 1 (R5/2)
  und rechnet überelastisch. Protokoll und Montagevorgabe nennen das
  Verfahren.
- Gewinde: Größe (M1 bis M68) und Steigung. Zur Wahl stehen das
  Regelgewinde nach DIN 13-1 und die Feingewinde der Schrauben nach
  DIN EN ISO 8765, zum Beispiel M12×1,5 und M12×1,25.
  Die aufgeklappte Liste zeigt die gewählte Größe in ihrer Mitte und
  einen Rollbalken für die übrigen. Ein Typ, der wie seine Größe heißt,
  übernimmt beim Wechsel der Größe deren Namen.
- Schraube und Montage: Kopfform, Klasse oder Werkstoff, Auflage- und
  Bohrungsdurchmesser, Schaft- und Schraubenlänge,
  Ersatzaußendurchmesser, Elastizitätsmodul, Reibungszahlen in Gewinde
  und Kopfauflage, Anziehfaktor, Ausnutzung der Streckgrenze,
  Setzbetrag, Temperatur der Schraube im Betrieb (voreingestellt 20 °C)
  und ihr Wärmeausdehnungskoeffizient α_S (voreingestellt 11,5 · 10⁻⁶/K
  wie die Vergütungsstähle der Tabelle A9), dazu das Häkchen
  „Passschraube“: Der Schaft füllt dann die Bohrung. Festigkeitsklassen
  sind 8.8, 10.9 und 12.9 nach DIN EN ISO 898-1 und A2-50, A2-70, A2-80,
  A4-50, A4-70, A4-80 nach DIN EN ISO 3506-1:2020-08, Tabelle 2
  (R_m = 500, 700, 800 MPa, R_p0,2 = 210, 450, 600 MPa; A1 und A3 wie
  A2, A5 wie A4; die Klasse 100 fehlt in Tabelle 7 von VDI 2230 Blatt 1
  und ist nicht enthalten). Der Wechsel zwischen Stahl und
  nichtrostendem Stahl setzt E_S und α_S auf 205 000 MPa und 11,5 oder
  auf 200 000 MPa und 16,0 (X5 CrNi 18-10, Tabelle A9). Dazu kommen
  4.6 und 5.6 (Dehngrenze ist die untere Streckgrenze R_eL, τ_B/R_m =
  0,70) und Schrauben, die nach ihrem Werkstoff bestellt werden:
  25CrMo4, 42CrMo4, 21CrMoV5-7, 40CrMoV4-6, X22CrMoV12-1, X5CrNi18-10,
  X5CrNiMo17-12-2, X6NiCrTiMoVB25-15-2 und NiCr20TiAl mit R_m, R_p0,2,
  E und α_T nach DIN EN 10269:2014-02, Tabellen 4, 5, A.1 und A.2, und
  TiAl6V4 nach Tabelle A9. Die Wahl setzt alle Kennwerte der Schraube;
  die Zeile zeigt R_m und R_p0,2. Das Scherfestigkeitsverhältnis der
  Werkstoffe ist der kleinste Wert ihrer Art in Tabelle 6: 0,65 für
  Vergütungsstahl, 0,80 für lösungsgeglühten Austenit, 0,60 für Titan.
  Eine Dauerhaltbarkeit nennt VDI 2230 nur für 8.8, 10.9 und 12.9. Bei
  einer Betriebstemperatur über 20 °C rechnen R8 und das Abscheren mit der
  Dehngrenze R_p0,2/T: nach DIN EN 10269:2014-02, Tabellen 6 und 7, für
  die Werkstoffe mit Namen (je nach Werkstoff bis 500 oder 650 °C,
  dazwischen linear), nach DIN EN ISO 3506-1:2020-08, Tabelle A.1, für
  A2 und A4 der Klassen 70 und 80 (Richtwerte bis 400 °C), für die Klasse
  50 mit der Zeile von X5CrNi18-10 oder X5CrNiMo17-12-2. Die Klassen 4.6
  bis 12.9 behalten ihre Festigkeit bis 150 °C. Wo kein Wert bekannt ist,
  auch bei 42CrMo4 über 60 mm und TiAl6V4, warnt die Eingabeprüfung und
  bietet ein Feld für den eigenen Wert an. Die Scherfestigkeit sinkt
  im selben Verhältnis wie die Dehngrenze; das ist eine Annahme, denn
  die Normen nennen keine Scherfestigkeit in der Wärme. Montage, Kopf
  und Schraubengewinde (R11) gelten bei Raumtemperatur. Ab 240 °C weist
  ein Hinweis auf die Relaxation hin, die nicht mitgerechnet wird. Für die
  A-Klassen gilt: τ_B/R_m = 0,80, 0,72, 0,68 nach Tabelle 7; Abscheren
  immer über den Spannungsquerschnitt A_S (Abschnitt 5.5.6.3, die
  Festigkeit im Schaft ist nicht bekannt); keine Dauerhaltbarkeit
  σ_ASV, da die Richtlinie in Abschnitt 5.5.3 auf Literatur verweist –
  R9 zeigt „nicht geprüft“; eine Mutter der Klasse 8 trägt die Klassen
  50 bis 80 (für Schrauben bis R_m = 800 MPa); der Senkkopf trägt
  80 % von A_S · R_m. Das Häkchen „D_A je Schraube aus der Lage
  berechnen“ gibt jeder Schraube ihren eigenen Ersatzaußendurchmesser
  nach VDI 2230 Blatt 1, 5.1.2.1: doppelter mittlerer Randabstand in der
  Trennfuge (Mittel der Abstände längs +x, −x, +z und −z bis zum Rand
  der Fläche, die beide Körper einer Trennfuge bedecken; bei mehreren
  Trennfugen der kleinste Wert), höchstens bis zum Rand der Bohrung der
  nächsten Schraube, D_A ≤ 2 · t − d_h. Das Formular zeigt die Werte je
  Schraube. Jede Schraube rechnet dann mit eigenem δ_P, Φ, F_Z und
  ΔF_Vth ihre Mindestmontagevorspannkraft und Restklemmkraft; die Tabelle
  „Nachgiebigkeiten und Kraftverhältnis“ und F_SA gelten für die Schraube
  mit der größten Axialkraft, die Tabelle „Ersatzaußendurchmesser je
  Schraube“ nennt D_A und Φ_K jeder Schraube. Ohne Häkchen gilt der
  eingegebene D_A für alle Schrauben des Typs. „Normwerte übernehmen“ setzt aus den Tabellen:
  Kleinstmaß der Kopfauflage nach DIN EN ISO 4014 oder DIN EN ISO 4762,
  Senkkopf nach DIN EN ISO 10642 mit Senkung nach DIN 74-1, Form F,
  Durchgangsloch nach DIN EN 20273, Reihe mittel, Mutter nach
  DIN EN ISO 4032, Scheiben nach DIN EN ISO 7089. Ein Feld, das diese
  Tabellen füllen, ist grün, solange es den Normwert für Größe und Art
  der Schraube hat, und gelb, wenn es nach dem Übernehmen davon abweicht;
  der Tooltip nennt den Normwert. Nach einem Wechsel von Größe oder Art
  werden die übernommenen Felder deshalb gelb, bis die Normwerte erneut
  übernommen sind. Für den Setzbetrag
  schlägt ein Menü die Richtwerte nach VDI 2230 Blatt 1, Tabelle 5, vor;
  es zählt die Auflagen und Trennfugen des Typs selbst.
- Zylindrische Senkung für den Kopf im obersten Körper: Die Klemmlänge
  wird um die Senkungstiefe kürzer, die 3D-Ansicht zeigt die Senkung im
  Körper und den Kopf darin.
- Senkkopf mit Innensechskant nach DIN EN ISO 10642:2026-06, M3 bis M20,
  in einer 90°-Kegelsenkung nach DIN 74-1:2000-11, Form F: Kopfmaße
  d_k,theor, d_k,max, d_k,min, k und D_a sowie Senkdurchmesser d_2 und
  Senktiefe t_1 sind voreingestellt und änderbar. Der Kopf liegt auf dem
  Kegelring zwischen max(d_h, D_a) und d_k,min; der Ersatz-
  Auflagedurchmesser d_W ist dessen mittlerer Durchmesser, die
  Klemmlänge beginnt in der Tiefe, in der der Kegel diesen Durchmesser
  hat. Die Schraubenlänge l zählt von der Kopfoberseite.
- Mutter, Innengewinde und Scheiben: bei der Durchsteckschraubverbindung
  die Festigkeitsklasse und der Auflagedurchmesser der Mutter sowie die
  Angabe, ob Kopf oder Mutter gedreht wird. Bei der Einschraubverbindung
  trägt der erste Körper das Innengewinde; wahlweise kommt der
  Auflagedurchmesser D_St in der Trennfuge dazu. Scheiben unter dem Kopf
  und unter der Mutter mit Loch- und Außendurchmesser, Dicke,
  Grenzflächenpressung und Elastizitätsmodul. Scheiben zählen zur
  Klemmlänge und erscheinen in der 3D-Ansicht.
- Exzentrisch verspannt und belastet: für Schrauben neben der Mitte der
  Trennfuge oder Lasten neben der Schraube, etwa an Flanschen und
  Deckeln. Eingabe sind vier Abstände in der Ebene durch Schraubenachse
  und Last: der Abstand der Last von der Schraubenachse, die
  Randabstände der Trennfuge zur Last hin und auf der Gegenseite sowie
  ihre Breite quer dazu. Eine Skizze zeigt, wo sie gemessen werden. Auf
  einem Lochkreis, der mit runden Körpern konzentrisch liegt, zeigt das
  Formular die Werte aus der Geometrie an; „eigener Wert“ ersetzt sie.
  Darunter stehen die daraus folgenden Werte der Richtlinie (s_sym, a,
  u, c_T, A_D, I_BT); s_sym, A_D und I_BT lassen sich ersetzen.

Typen eines Schraubenfelds dürfen sich in allem außer dem Nenndurchmesser
unterscheiden: VDI 2230 Blatt 2, Abschnitt 6.3.1.1, gibt für
unterschiedliche Nenndurchmesser nur Schwerpunkt und
Flächenträgheitsmomente an, Gl. (3) bis (6), die Schraubenkräfte ab
Gl. (11) aber nur für gleiche Nenndurchmesser. Bei unterschiedlichen
Nenndurchmessern meldet die Prüfung einen Hinweis, und
Starrkörpermechanik und Einschraubennachweis enden mit einer benannten
Meldung.

## Krafteinleitung und Klemmkraft

Die Klemmkraft F_KP, die jede
Verschraubungsstelle mindestens halten muss (zum Beispiel zum Dichten), und
der Krafteinleitungsfaktor n. Zur Wahl stehen die Kräfte aus dem
Starrkörpermodell (n = 1 für die Schraubenzusatzkraft, n = 0 für die
Klemmkraft), ein vorgegebener Faktor n oder der Faktor nach VDI 2230
Blatt 1, Tabelle 2, aus Verbindungstyp SV 1 bis SV 6, a_k und l_A mit
linearer Interpolation.

## Verbindung prüfen und berechnen

Der Knopf unter der 3D-Ansicht prüft
die Eingaben; ohne Fehler laufen die gewählten Berechnungen. Solange die
FE-Rechnung läuft, heißt er „Berechnung abbrechen“ und beendet sie. Jede
Änderung der Eingabe hebt die Prüfung auf.

## Eingabeprüfung

Die Eingaben werden laufend geprüft; die Befunde stehen unter der Tabelle,
die sie betreffen, und nennen Element, Maße und Abhilfe. Geprüft werden unter
anderem: Maße und Werkstoffwerte größer als null, Außendurchmesser eines Rings
größer als seine Bohrung, Überdeckung der Körper, Anzahl und Abstand der
Lochbilder, Bohrungen vollständig in jedem Körper mit dem Randabstand der
Achse, Überschneidung von Bohrungen und Kopfauflagen, der Schraubentyp jedes
Lochbilds und je verwendetem Typ d_h über d, d_W über d_h, D_A über d_h,
Schaft- und Schraubenlänge gegen die Klemmlänge, Tiefe und Durchmesser der
Senkung, beim Senkkopf d_k,min über dem Innenrand des Kegelrings, d_2 über
d_k,min, ein Senkkegel flacher als der oberste Körper und keine zylindrische
Senkung oder Scheibe unter dem Kopf. Die Befunde eines Typs stehen in dessen Formular. Fehler sperren die
Berechnungen, Hinweise nicht.

## Zahlenfelder

Zahlenfelder nehmen Komma und Punkt als Dezimaltrennzeichen und zeigen den
Wert mit Komma. Der erste Klick markiert die ganze Zahl, sodass Tippen sie
ersetzt; ein zweiter Klick setzt den Cursor an die Stelle unter dem Zeiger.
Entf auf einer ganz markierten Zahl setzt sie auf 0,0.

Zahlenfelder nehmen auch Rechenausdrücke: `+ - * / ^` und Klammern, die
Funktionen `sin() cos() tan() asin() acos() atan()`, `sqrt()` für die
Quadratwurzel (auch `sqr()`), `pi()` sowie `deg()` (Bogenmaß in Grad) und `rad()` (Grad in
Bogenmaß). Winkel stehen im Bogenmaß, etwa `cos(rad(30))`. `^` bindet nach
rechts und stärker als ein Vorzeichen: `-2^2` ergibt −4. Jede Funktion hat
genau ein Argument, deshalb ist das Komma auch in Ausdrücken immer
Dezimaltrennzeichen: `sqrt(2,25)` ergibt 1,5. Ein Ausdruck gilt, sobald das
Feld die Tastatur abgibt (Enter, Tabulator oder ein Klick daneben); das Feld
zeigt dann sein Ergebnis. Ein Ausdruck ohne Ergebnis, etwa eine Division
durch null, lässt den Wert unverändert, bleibt in der Fehlerfarbe stehen und
nennt den Grund im Tooltip. Felder für Anzahlen nehmen nur Ausdrücke mit
ganzzahligem Ergebnis.

## Rückgängig

**Rückgängig** und **Wiederholen** im Menü **Bearbeiten** (Strg+Z, Strg+Y oder Strg+Umschalt+Z)
gelten für alle Eingaben: Werte, Auswahlfelder, hinzugefügte und gelöschte
Zeilen und geladene Beispiele. Das Tippen in einem Feld bildet einen
Schritt; es bleiben 200 Schritte. Solange ein Textfeld die
Tastatur hat, wirken die Tasten auf dessen Text. Das Öffnen einer Datei beginnt
die Schrittfolge von vorn, damit kein Schritt die Eingabe einer anderen Datei
unter den Namen der geöffneten legt. „Alles löschen“ im selben Menü setzt die
Eingaben auf ein leeres Projekt zurück; auch das nimmt Rückgängig zurück.

## Menü und Statuszeile

Das Menü **Datei** beginnt ein neues Projekt (Strg+N), öffnet (Strg+O) und
speichert (Strg+S) und exportiert die Ergebnisse als PDF-Protokoll oder als
CSV-Tabelle; beide Exporte stehen auch als Knöpfe über den Ergebnissen. Weichen die Eingaben von der Projektdatei ab, fragt BoltJointCheck vor
dem Schließen des Fensters, vor dem Öffnen einer anderen Datei und vor dem
Laden eines Beispiels, ob sie gespeichert oder verworfen werden. Die
Statuszeile am unteren Fensterrand zeigt die Projektdatei, mit dem Zusatz
„geändert“, solange Eingaben ungespeichert sind,
ob die Verbindung geprüft ist oder wie weit die FE-Rechnung ist, die Zahl der
Modellfehler und Hinweise und ob eine Grafikkarte mitrechnet. **Einstellungen**
schaltet unter „Rechenleistung großer FE-Modelle“ die Grafikkarte und die FP32-Zerlegung auf dem Prozessor und startet den
Leistungstest (siehe [Leistungstest](performance.md#leistungstest)); **Über BoltJointCheck** nennt Version, Prozessorkerne und
die gefundene Grafikkarte. Hinter der Versionsnummer stehen der Commit und sein Datum, aus dem
das Programm gebaut ist, ein + hinter dem Commit heißt: mit Änderungen darüber hinaus. Dieselbe
Angabe steht in der Fußzeile jedes Protokolls.

## Beispiele

Das Untermenü **Datei → Beispiele** lädt die Projektdateien des Ordners `samples/`, die in
das Programm eingebaut sind: ein Schraubenfeld mit vier Schrauben, eine
Schraubenreihe für den gebetteten Biegebalken, die Beispiele B1
(Zentralschraube am Hydraulikkolben) und B2 (Scheibenkupplung) aus VDI 2230
Blatt 1, Anhang B, B3 (Schwungrad mit hohler Zentralschraube, die ein
Drehmoment durch Reibung überträgt), die exzentrischen Beispiele B4 (Pleuelverschraubung mit
überelastisch angezogener Taillenschraube) und B5 (Zylinderdeckel), ein Flanschdeckel aus einer Aluminiumlegierung mit
acht Schrauben M6 auf einem Lochkreis unter Biegemoment, mit einem Rohr unter
dem Innenflansch, sowie ein Deckel mit vier Senkschrauben M10 nach
DIN EN ISO 10642 auf einer Grundplatte mit Innengewinde und derselbe
Flanschdeckel mit einem O-Ring SC 266 (202,79 × 3,53 mm, 70 Shore A) für Gas in einer Ringnut der Trennfuge nach DIN ISO 3601-2. Dieselben Dateien dienen den Tests als Eingabe und lassen
sich mit „Öffnen“ auch von außen laden.

Gestartet mit `--write-examples` schreibt das Programm die Beispiele als
Projektdateien in den Ordner `BoltJointCheck/Beispiele` in den Dokumenten des Benutzers,
gibt diesen Ordner aus und endet. Gleichnamige Dateien dort bleiben, wie sie
sind, denn sie können eigene Änderungen enthalten.

## Projekte öffnen

Der Dialog „Öffnen“ beginnt im Ordner der offenen Datei; ist keine Datei offen,
im Ordner der Beispiele, wenn es ihn gibt.

Eine Projektdatei öffnet sich auch, wenn man sie aus dem Dateimanager auf das
Fenster zieht und loslässt, oder wenn ihr Pfad beim Start übergeben wird:
`boltjointcheck Verbindung.bjc`. Damit wirken unter Windows das Ablegen auf
`boltjointcheck.exe`, „Öffnen mit“ und eine Dateizuordnung für `.bjc`. Von mehreren
abgelegten Dateien öffnet sich die erste Projektdatei; die übrigen nennt der
Hinweis in der Befehlsleiste. Wie beim Öffnen über den Dialog fragt das
Programm nach, wenn Eingaben ungespeichert sind, und die Schrittfolge
beginnt von vorn.

## Achsen

Achsen wie in VDI 2230 Blatt 2: Das Schraubenfeld liegt in der x-z-Ebene, y
zeigt in Richtung der Schraubenachsen; x, y, z bilden ein Rechtssystem. Die
Draufsicht zeigt z nach rechts und x nach oben.

## 3D-Ansicht

Die Verbindung erscheint als räumliches Modell in Parallelprojektion: Körper
und Anschlusskonstruktionen durchscheinend, Schrauben mit Kopf und Mutter.
Jeder Körper zeigt die Bohrung jeder Schraube, die durch ihn geht, mit
dunkler Öffnung auf seinen Flächen: die Durchgangsbohrung d_h, im
Gewindekörper der Einschraubverbindung den Nenndurchmesser d, im obersten
Körper eine Senkung mit Wand, Grund und Rand oder einen Senkkegel mit dem
kegeligen Kopf darin. Eine Fase d_ha an der Bohrung erscheint als Kegel von
45° unter dem Kopf und, bei Durchsteckschraubverbindungen, unter der Mutter. Eine
Ringnut zeigt Öffnung, Wände und Grund, ein O-Ring nach DIN ISO 3601 liegt
eingebaut darin: auf die Nuttiefe gedrückt, mit dem Querschnitt seiner
Schnur als Ellipse gleicher Fläche. Voreingestellt sind Schrägbild,
Draufsicht z–x, Ansicht z–y und Ansicht x–y. Ein Achsenkreuz mit farbigen,
benannten Achsen dreht sich mit dem Modell.

Der Schalter **Schrauben** blendet Schrauben, Muttern und Scheiben aus, im
Modell wie im FE-Netz. Dann liegen die Bohrungen und die Auflageflächen frei,
und die Farbskala des FE-Netzes gilt nur für die gezeigten Körper.

Über dem Modell liegen Marken, die sich mit zwei Schaltern ausblenden lassen:

- **Lasten**: Jede Kraft ist ein Pfeil, der an ihrem Angriffspunkt beginnt
  und in Kraftrichtung zeigt, mit Name und Betrag; ein Lot zeigt die Lage des
  Punkts über der Trennfuge. Ein Moment ist ein Bogen um seine Achse durch den
  Angriffspunkt im Drehsinn des Moments (rechtshändig um die Achse), mit
  Betrag in Nm. Das Moment wird geteilt, wie die Rechnung es teilt: M_B um
  eine Achse in der Trennfuge und M_T um die Schraubenrichtung y, in zwei
  Farben. Zu jedem Bogen gehört ein dünner Pfeil mit zwei Spitzen längs der
  Achse durch die Bogenmitte; er zeigt nach der Rechte-Hand-Regel in
  Richtung des Momentvektors. So bleibt das Moment aus jeder Richtung lesbar: Von der Seite wird
  der Bogen zum Strich, der Pfeil zeigt dann seine volle Länge; längs der
  Achse ist der Bogen ein Kreis, und der Pfeil erscheint als Ring mit Punkt
  (zum Betrachter) oder Kreuz (vom Betrachter weg). Der Betrag steht so nah
  wie möglich neben der Pfeilspitze, vom Modell weg, ohne Bogen, Pfeil,
  Kraftpfeil oder Schraubenköpfe zu verdecken; muss er dafür abrücken,
  führt eine dünne Linie in seiner Farbe zur Pfeilspitze. Der Bogen des
  größten Moments reicht über gut die Hälfte des Modells. Die größte
  Kraft und das größte Moment bekommen eine feste Größe im Verhältnis zur
  Verbindung, kleinere schrumpfen höchstens auf knapp die Hälfte; so bleiben
  die Marken an kleinen wie an großen Verbindungen lesbar. Ist die
  FE-Rechnung gewählt, zeigen kurze Pfeile auf die gehaltene Fläche, auch
  auf Stirnfläche und Mantel einer Anschlusskonstruktion; am Innenmantel
  zeigen sie nach außen.
- **Schraubenkräfte**: Nach der Prüfung steht auf jedem Kopf ein Pfeil
  längs der Schraubenachse: Zug zeigt vom Kopf weg, Druck auf den Kopf. Die
  Länge wächst mit dem Betrag, die Farbe ordnet den Wert zwischen kleinster
  und größter Last ein; eine Farbskala am Rand nennt diese Werte. Gezeigt
  wird die Größe des gewählten Verfahrens: die Axialkraft F_A der
  Starrkörpermechanik oder die Schraubenzusatzkraft F_SA der FE-Rechnung. Bis
  16 Schrauben trägt jeder Pfeil seinen Wert, darüber nur die kleinste und
  die größte Last.

Nach einer FE-Rechnung zeigt der Schalter **FE-Netz** statt des Modells das
Netz der Rechnung: die Oberfläche jedes Körpers mit Anschlusskonstruktion,
jeder Scheibe und jeder Volumenschraube mit den Kanten ihrer Elemente.
Schrauben nach Blatt 1 und Zylinder mit Endfedern sind in der Rechnung
Balken ohne Elemente; das Netzbild zeigt sie mit Schaft, Kopf und Mutter des
Modells, verschoben mit ihren beiden Enden, dazwischen linear. Gefärbt wird
nach Teilen, nach dem Betrag der Verschiebung, nach der Vergleichsspannung
nach von Mises, nach der Pressung in den Trennfugen oder nach deren Zustand,
haftend, gleitend oder offen, jeweils unter Vorspannung oder unter
Betriebslast; unter Betriebslast enthalten Verschiebung und Spannung die der
Vorspannung. Die Wahl „nur Last“ zeigt die Verschiebung, die die Betriebslast
zur Vorspannung hinzufügt, als Farbe und als überhöhte Verformung. Die Spannung an einem Punkt ist der Mittelwert der Elemente,
die ihn teilen, jedes in seiner Mitte genommen; Spitzen an Kanten und
Auflagen fallen dadurch niedriger aus als im Element. Pressung und Zustand
zeigen nur die Flächen der Trennfugen. Ein Eckpunkt nimmt dort den
Mittelwert über sich und die Seitenmittenknoten der angrenzenden Kanten, ein
offenes Paar zählt mit null; die quadratischen Elemente tragen den größten
Teil der Pressung in den Seitenmitten. Er ist offen, wenn keiner dieser
Knoten geschlossen ist, und gleitet, wenn mehr der geschlossenen gleiten
als haften. Die Farbskala reicht bis zu dem Wert, den 98 % der Fläche nicht
überschreiten, jeder Punkt mit einem Drittel der Dreiecke um ihn gezählt;
Punkte darüber tragen die Farbe des oberen Endes, und die Legende nennt den
größten Wert. So bestimmen die Spitzen unter den Köpfen nicht die Farbe des
ganzen Bauteils. Welche Teile die Skala festlegen, steht in den
Einstellungen: Körper und Scheiben (voreingestellt), die Schrauben oder alle
sichtbaren Teile. Die Schrauben sind viel höher beansprucht als die Körper;
mit einer gemeinsamen Skala blieben die Körper fast einfarbig, und das
Ausblenden der Schrauben ließe die Skala springen. „Verformung
überhöht“ verschiebt jeden Punkt um seine Verschiebung, mit einem runden
Faktor, der die größte Verschiebung auf ein Zwanzigstel der Modellgröße
bringt. Eine Legende links oben nennt Größe, Lastschritt, Farbskala und
Faktor.

Zwei Steuerungen stehen zur Wahl:

| Steuerung | Drehen | Verschieben | Zoomen |
| --- | --- | --- | --- |
| Maus | links ziehen, Umschalt + Mitte ziehen | Mitte oder rechts ziehen | Mausrad, auf den Zeiger |
| Touchpad | zwei Finger, ziehen | Umschalt + zwei Finger, Umschalt + ziehen | Pinch, Strg + zwei Finger, Strg + ziehen |

Ein Doppelklick passt das Modell wieder in die Fläche ein.

## Einstellungen

Ganz oben in den Einstellungen steht die Sprache. Oberfläche, Ergebnisse und
PDF-Protokoll wechseln sofort; die Formelzeichen bleiben in jeder Sprache die
der VDI 2230. Ohne eigene Wahl folgt BoltJointCheck der Sprache des Systems, und wo es
diese nicht kennt, spricht es Englisch.

Darunter stehen Name, Firma und Abteilung des Bearbeiters. Sie erscheinen auf
dem PDF-Protokoll und bleiben auf dem Rechner: In die Projektdatei kommen sie
nicht, wer sie weitergibt, gibt also keinen Namen weiter. Der Prüfer gehört
zum Projekt und steht in der Projektdatei.

BoltJointCheck merkt sich beim Beenden seine Einstellungen und stellt sie beim
nächsten Start wieder her: Größe und Lage des Fensters und damit den
Monitor, auf dem es öffnet, auf- und zugeklappte Listenpunkte,
Scrollpositionen, die gewählten Berechnungsverfahren, die angezeigten Lasten
und die Parametrierung der FE-Rechnung (Netz, Schraubenmodell, Ankopplung
der Köpfe, Einstellungen der Volumenschraube). Ein geöffnetes Projekt behält
seine eigene FE-Parametrierung; Lastangriff, Lagerung und Vorspannkraft
gehören immer zum Projekt.

Die Einstellungen stehen in der Datei `app.ron`, unter Linux in
`~/.local/share/boltjointcheck/`, unter Windows in `%APPDATA%\boltjointcheck\data\`. Wer sie
löscht, startet mit den Voreinstellungen.
