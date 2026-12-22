# BoltJointCheck

*English version: [README.en.md](README.en.md)*

Berechnung von Mehrschraubenverbindungen in Anlehnung an VDI 2230 Blatt 2.
Die Verbindung wird in Tabellen beschrieben und gezeichnet. Nach
„Verbindung prüfen und berechnen“ laufen die gewählten Berechnungen, die
Ergebnisse erscheinen als Tabellen. BoltJointCheck spricht Deutsch und Englisch;
die Sprache steht in den Einstellungen.

Wie man mit BoltJointCheck Schritt für Schritt zu einem belastbaren Ergebnis kommt,
zeigt die Anleitung [docs/howto.md](docs/howto.md) an Beispielen, die als
Projektdateien im Programm stecken.

Fertige Programme hängen an den
[Releases](https://github.com/schnebeck/BoltJointCheck/releases): `boltjointcheck` für Linux,
`boltjointcheck.exe` als einzelne Datei für Windows und das Einrichtungsprogramm
`boltjointcheck-setup.exe`. Wie man selbst baut, steht unter [Bauen](#bauen).

![Kreisflansch mit acht Schrauben unter Biegung: links die Eingabetabellen, rechts die 3D-Ansicht mit den Axialkräften der Schrauben und darunter die Ergebnisse](docs/screenshots/flange-circle.png)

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

![Zwei Platten mit vier Schrauben unter einer schrägen, außermittigen Kraft](docs/screenshots/bolt-pattern.png)

Im Beispiel `bolt-pattern.bjc` greift eine schräge Kraft neben dem
Lochbild an. Die Ansicht zeigt den Lastpfeil, die Ergebnistabelle die Längs-
und Querkräfte jeder Schraube und die höchstbelasteten Schrauben.

![Verspannungsschaubild der Schraube M12: links die kleinste Vorspannkraft mit Restklemmkraft und erforderlicher Klemmkraft, rechts die größte mit der Schraubenkraft](docs/screenshots/joint-diagram.png)

Unter den Ergebnissen steht für jeden Schraubentyp sein
Verspannungsschaubild, hier aus demselben Beispiel. Links ist die Schraube
so schwach angezogen, wie es im Betrieb vorkommen kann: Von F_Vmin = 23,6 kN
bleiben unter Last 17,3 kN Klemmkraft, und 11,7 kN sind nötig, damit nichts
gleitet. Rechts ist sie so stark angezogen, wie sie darf, und trägt mit der
Last 44,4 kN.

### FE-Rechnung im Bild

Nach der FE-Rechnung zeigt die Ansicht das Netz, auf dem gerechnet wurde,
gefärbt nach dem gewählten Ergebnis. Die vier Bilder stammen aus
`flange-circle.bjc`, gerechnet mit Volumenschrauben auf dem feinen Netz:
Acht Schrauben M6 verbinden einen Flansch aus Vergütungsstahl mit einem
Blinddeckel aus Aluminium. Der Deckel ist an seinem Umfang gehalten, am
Ende des Rohrs greift ein Biegemoment von 2400 Nm an.

![FE-Netz des Flanschs, gefärbt nach der Vergleichsspannung unter Betriebslast, die Verformung 200-fach überhöht](docs/screenshots/fe-stress.png)

Die Vergleichsspannung nach von Mises unter Betriebslast, die Verformung
200-fach überhöht. Am höchsten ist sie unter den Schraubenköpfen. Die
Farbskala endet dort, wo 98 % der Fläche von Körpern und Scheiben
darunterliegen; so bleibt auch der Verlauf im Flansch zu sehen, und die
Legende nennt den Spitzenwert dazu.

![Pressung in der Trennfuge nach dem Vorspannen, von oben gesehen](docs/screenshots/fe-pressure-preload.png)

Die Pressung in der Trennfuge nach dem Vorspannen, von oben gesehen. Jede
Schraube drückt einen Ring um ihre Bohrung an. Zwischen den Schrauben
lässt die Pressung nach, und am Außenrand liegen die Teile stellenweise
schon jetzt nicht mehr aufeinander (grau).

![Zustand der Trennfuge unter dem Biegemoment: eine Hälfte offen, die andere angedrückt](docs/screenshots/fe-interface-state.png)

Unter dem Biegemoment öffnet sich die Fuge auf der gezogenen Seite (grau).
Auf der gedrückten Seite bleibt sie geschlossen und gleitet in ihrer Ebene
(orange); grün wären haftende Stellen.

![Verschiebung durch die Betriebslast allein, 500-fach überhöht](docs/screenshots/fe-displacement-load.png)

Die Verschiebung durch die Betriebslast allein, 500-fach überhöht: Die
Farben zeigen, wie weit sich jeder Punkt gegenüber dem vorgespannten Zustand
bewegt. Die Schrauben sind ausgeblendet, damit Bohrungen und Auflagen zu
sehen sind.

## Arbeitsweise

1. **Körper**: verspannte Teile als Rechteck, Scheibe oder Ring mit Lage und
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
   FE-Rechnung (siehe „FE-Rechnung im Programm“); die 3D-Ansicht zeigt die
   Nut im Körper.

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
2. **Werkstoffe der Körper**: jeder Körper mit eigenem Elastizitätsmodul E,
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
3. **Schrauben und Lochbilder**: jede Zeile ist eine Einzelschraube oder ein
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
4. **Verbindung**: was für alle Verschraubungsstellen gilt: Verbindungsart
   (Durchsteck- oder Einschraubverbindung), Reibungszahl der Trennfuge,
   geforderte Sicherheit gegen Gleiten und Lastverhältnis. Die Anzahl der
   Trennfugen, die mitfedernde Höhe h_F des gebetteten Biegebalkens und die
   übrigen seltenen Angaben stehen aufklappbar darunter. Das Lastverhältnis reicht von 1 (ruhend) über 0
   (schwellend) bis −1 (wechselnd). Unter 0 ziehen die Lasten in
   Gegenrichtung auch an Schrauben, die sie in der eingetragenen Richtung
   entlasten; jeder Nachweis nimmt je Schraube den ungünstigeren Zustand.
   Die Querkraft zählt dabei immer mit ihrem größeren Wert; zwischen 0 und
   −1 liegt das auf der sicheren Seite.
5. **Lasten**: Kraft und Moment mit Angriffspunkt; y ist die Höhe über der
   Trennfuge.
6. **Weitere Angaben zur Schraube**, aufklappbar unter jeder Zeile mit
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
7. **Krafteinleitung und Klemmkraft**: die Klemmkraft F_KP, die jede
   Verschraubungsstelle mindestens halten muss (zum Beispiel zum Dichten), und
   der Krafteinleitungsfaktor n. Zur Wahl stehen die Kräfte aus dem
   Starrkörpermodell (n = 1 für die Schraubenzusatzkraft, n = 0 für die
   Klemmkraft), ein vorgegebener Faktor n oder der Faktor nach VDI 2230
   Blatt 1, Tabelle 2, aus Verbindungstyp SV 1 bis SV 6, a_k und l_A mit
   linearer Interpolation.
8. **Verbindung prüfen und berechnen**: Der Knopf unter der 3D-Ansicht prüft
   die Eingaben; ohne Fehler laufen die gewählten Berechnungen. Solange die
   FE-Rechnung läuft, heißt er „Berechnung abbrechen“ und beendet sie. Jede
   Änderung der Eingabe hebt die Prüfung auf.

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

**Rückgängig** und **Wiederholen** im Menü **Bearbeiten** (Strg+Z, Strg+Y oder Strg+Umschalt+Z)
gelten für alle Eingaben: Werte, Auswahlfelder, hinzugefügte und gelöschte
Zeilen und geladene Beispiele. Das Tippen in einem Feld bildet einen
Schritt; es bleiben 200 Schritte. Solange ein Textfeld die
Tastatur hat, wirken die Tasten auf dessen Text. Das Öffnen einer Datei beginnt
die Schrittfolge von vorn, damit kein Schritt die Eingabe einer anderen Datei
unter den Namen der geöffneten legt. „Alles löschen“ im selben Menü setzt die
Eingaben auf ein leeres Projekt zurück; auch das nimmt Rückgängig zurück.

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
Leistungstest (siehe Abschnitt FE-Kern); **Über BoltJointCheck** nennt Version, Prozessorkerne und
die gefundene Grafikkarte. Hinter der Versionsnummer stehen der Commit und sein Datum, aus dem
das Programm gebaut ist, ein + hinter dem Commit heißt: mit Änderungen darüber hinaus. Dieselbe
Angabe steht in der Fußzeile jedes Protokolls.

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

Achsen wie in VDI 2230 Blatt 2: Das Schraubenfeld liegt in der x-z-Ebene, y
zeigt in Richtung der Schraubenachsen; x, y, z bilden ein Rechtssystem. Die
Draufsicht zeigt z nach rechts und x nach oben.

### 3D-Ansicht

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

### Dateien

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

### Variantenreihe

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

### Stapel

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

### Einstellungen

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

## Berechnungen

| Berechnung | Modell |
| --- | --- |
| Lastverteilung nach Starrkörpermechanik | VDI 2230 Blatt 2:2014-12, Abschnitt 6.3.1, für gleiche Nenndurchmesser im Schraubenfeld (Satz nach Gl. (10) in Abschnitt 6.3.1.1); bei unterschiedlichen Nenndurchmessern gibt es kein Ergebnis. Schwerpunkt nach Gl. (1) und (2). Querkräfte: gleichmäßiger Anteil der Querkraft plus Anteil des Torsionsmoments proportional zum Schwerpunktabstand, Gl. (12) bis (15). Stehen alle Schrauben im Schwerpunkt, etwa eine einzelne Zentralschraube, trägt jede ihren Anteil M_Y des Torsionsmoments durch Reibung in ihrer Trennfuge, Blatt 1, (R2/1), wie in Beispiel B3. Axialkräfte: gleichmäßiger Anteil der Zugkraft plus Anteil der Biegemomente in der vereinfachten Form nur mit dem Steiner-Anteil, Gl. (19) und (25), angewandt in den Hauptachsen des Schraubenfelds. Wahlweise kippt die Verbindung unter Biegemomenten um eine feste Drehachse an der Kante der Trennfuge auf der gedrückten Seite, Abschnitt 6.3.1.4 mit Gl. (23) und Bild 11: Jede Schraube trägt M · d_i/Σ d², mit d_i ihrem Abstand von der Kante, und die Kante nimmt die Summe als Druck auf. Die Kante liegt am Rand der beiden Körper an der Trennfuge, am inneren der beiden Ränder; das ist genau, wenn ein Umriss im anderen liegt. So trägt auch eine einzelne Schraube oder eine Schraubenreihe ein Moment um ihre eigene Linie. Wechselt die Last ihre Richtung, kippt die Verbindung unter der Unterlast um die gegenüberliegende Kante, mit anderen Hebelarmen; die Tabelle nennt dann beide Axialkräfte. Eine Last lässt sich als Innendruck auf einen Deckel kennzeichnen, der als Kreisplatte am Lochkreis ringsum eingespannt ist, Abschnitt 6.3.2.4: Ihr F_y ist p · A_I, und das Einspannmoment nach Gl. (43) gibt jeder Schraube zusätzlich F_AM = p · A_I/(4 · n_S) nach Gl. (44), zusammen F_Amax = 1,25 · p · A_I/n_S nach Gl. (46). Die Eingabeprüfung warnt, wenn die Schrauben nicht auf einem Kreis stehen oder ein Schraubentyp exzentrisch belastet ist und die Biegung der Platte damit doppelt zählt. Wahlweise verteilt sich die Querkraft längs einer Schraubenreihe elastisch nach Abschnitt 6.6.3.2: Das Quersteifigkeitsverhältnis κ = t/((1 + ν) · w · l_K) nach Gl. (67) kommt aus der Teilung t, der Querzahl ν des Körpers unter dem Kopf und der Klemmlänge l_K des Schraubentyps der ersten Schraube. Bei einer Einschraubverbindung trägt Schraube i, von der Krafteinleitung abgewandt gezählt, den Anteil (1 + κ)^(i−1)/Σ (1 + κ)^(j−1) nach Gl. (68) und (72), bei einer Durchsteckschraubverbindung aus zwei gleich dicken Platten den Mittelwert beider Zählrichtungen nach Gl. (70). Die Krafteinleitung ist die Seite der Reihe, auf der die Lasten im Mittel angreifen, gewichtet mit ihrer Kraft längs der Reihe; der Anteil quer zur Reihe bleibt gleichmäßig nach Gl. (61). Die Sicherheit gegen Gleiten S_G jeder Schraube, Gl. (73), rechnet mit diesen Querkräften. Stehen die Schrauben nicht auf einer Linie, warnt die Eingabeprüfung, und die Anteile bleiben gleich. Für Passschrauben (Abschnitt 6.6.4) nennt Blatt 2 kein Rechenmodell. |
| Einschraubennachweis | VDI 2230 Blatt 1:2015-11, Rechenschritte R2 bis R13 für zentrisch oder exzentrisch verspannte und belastete Verschraubungsstellen. Nachgiebigkeit der Schraube nach Gl. (19) bis (31). Der Schaft kann aus Abschnitten bestehen, vom Kopf aus gezählt, etwa der Taille d_T einer Taillenschraube und einem Zentrierbund; jeder Abschnitt ist ein eigenes Stück nach Gl. (19), der glatte Schaft nimmt den Rest von l_1 ein. Der kleinste Querschnitt A_0 mit d_0, A_S oder ein dünnerer Abschnitt, trägt (R7/2) und die Spannungen in R8. Eine Hohlschraube hat die Längsbohrung d_b durch Kopf, Schaft und Gewinde wie in Beispiel B3: Jeder Querschnitt der Schraube verliert π/4 · d_b², das Muttergewinde behält A_N; in (R7/2) steht für d_0 der Durchmesser (d_0³ − d_b³)/(d_0² − d_b²) des voll plastifizierten Rings, W_Ppl = π/12 · (d_0³ − d_b³), in R8 W_P = π/16 · (d_0⁴ − d_b⁴)/d_0, in R9 tragen A_S und W_S ohne die Bohrung, und R11 rechnet mit R_m,max · A_S = F_Mzul, wie die Richtlinie für die Abschätzung bei Hohlschrauben. Das Volumenmodell der Schraube in der FE-Rechnung hat keine Bohrung; die Eingabeprüfung warnt dann. Trägt eine Schraube ein Torsionsmoment M_Y um ihre Achse, verlangt (R2/1) F_KQerf = (F_Q + M_Y/r_a)/(q · μ_T) mit dem mittleren Reibradius r_a der Trennfuge, ohne eigenen Wert (D_A + d_h)/4. Nachgiebigkeit der Platten nach Abschnitt 5.1.2.1 aus Verformungskegel und Verformungshülse, Gl. (46) bis (50) mit Kegelwinkel und Grenzdurchmesser nach Gl. (39) bis (45); Körper und Scheiben gehen mit ihrem eigenen E-Modul als Teilverformungskörper ein, Gl. (52) und (53). Bei einer Senkung beginnt der Verformungskegel an deren Grund. Für den Senkkopf nach DIN EN ISO 10642 gelten Annahmen außerhalb VDI 2230, die die Ergebnistabelle „Senkkopf im Senkkegel“ einzeln ausweist: Kopfreibung im 90°-Kegel mit μ_K / sin(α/2) am mittleren Durchmesser des Kegelrings zwischen max(d_h, D_a) und d_k,min; Flächenpressung auf der Projektion π/4 · (d_k,min² − D_i²); l_SK = 0,4 · d wie für Innensechskant nach Gl. (31); dieser mittlere Durchmesser als Ersatz-Auflagedurchmesser d_W des Verformungskegels; Beginn der Klemmlänge in der Tiefe, in der der Kegel d_W hat, wie bei der zylindrischen Senkung von der Oberfläche gemessen. Die Tragfähigkeit des Kopfs ist die Mindestbruchkraft nach DIN EN ISO 10642, Tabelle 5 (80 % der Werte nach DIN EN ISO 898-1), ohne Tabellenwert 80 % von R_m · A_s; sie wird gegen F_Smax als Sicherheit S_K geprüft. Kraftverhältnis nach Gl. (80) und (81), Setzen nach Gl. (113). Die Festigkeit des Gewindes in R9 ist bei schlussvergüteten Schrauben σ_ASV nach Gl. (170), bei schlussgewalzten σ_ASG = (2 − F_Sm/F_0,2min) · σ_ASV nach Gl. (171) mit der mittleren Schraubenkraft F_Sm nach Gl. (172) und F_0,2min = R_p0,2min · A_0; unter F_Sm/F_0,2min = 0,3, dem unteren Ende des Gültigkeitsbereichs, rechnet BoltJointCheck mit 0,3. Feingewinde hält weniger aus: In der Klasse 12.9 rechnet BoltJointCheck mit dem 0,7-Fachen, dem in Abschnitt 5.5.3 genannten größten Abzug; für andere Klassen gibt die Richtlinie keinen Wert, dort weist die Eingabeprüfung darauf hin. Für weniger als N_D = 2 · 10⁶ Schwingspiele lässt sich je Schraubentyp die Zeitfestigkeit nach Gl. (173) und (174) wählen, schlussgewalzt nie unter schlussvergütet; die Eingabeprüfung verlangt mehr als 10⁴ Schwingspiele. Die Schraubenkräfte F_A und F_q kommen aus der Starrkörpermechanik; nach VDI 2230 Blatt 2, Bild 2, Fußnote a, zählt dabei ohne weitere Angabe die Schraubenzusatzkraft mit n = 1 und die Klemmkraft mit n = 0. Mit einem Krafteinleitungsfaktor n nach VDI 2230 Blatt 1, Abschnitt 5.2.2.2, gilt für beide Φ_n = n · Φ_K, Gl. (83). Die erforderliche Klemmkraft ist nach (R2/4) der größere Wert aus F_KQ und der geforderten Klemmkraft F_KP. In die Mindestmontagevorspannkraft nach (R5/1) geht nur eine Zugkraft als Entlastung ein: Eine Druckkraft erhöht die Klemmkraft in der Trennfuge (Abschnitt 3.2 bei Gl. (7)), die größte Entlastung ist dann der Zustand ohne Last. Der Nachweis läuft je Schraubentyp über die Schrauben dieses Typs und liefert je Typ seine Tabellen; bei mehreren Typen nennt jede Tabelle ihren Typ. Die Schrauben eines Typs werden gleich angezogen: Jede Verschraubungsstelle hat ihre eigene Nachgiebigkeit der Platten, ihr Kraftverhältnis, ihren Setzbetrag und ihre Axialkraft unter Ober- und Unterlast; jede Prüfung nimmt die Schraube, die für sie am ungünstigsten ist. Die größte Mindestmontagevorspannkraft bestimmt R7, die größte Zugspannung mit Biegung R8, der größte Ausschlag R9, die größte Kraft auf die Auflage R10, die kleinste Restklemmkraft und das Gleiten R12. Gewindemaße aus DIN 13-1:1999-11, Festigkeiten der Schrauben je nach Klasse oder Werkstoff aus DIN EN ISO 898-1:2013-05, DIN EN ISO 3506-1:2020-08, DIN EN 10269:2014-02 oder VDI 2230 Blatt 1, Tabelle A9. Scheiben zählen als verspannte Teile zur Klemmlänge. Die Flächenpressung (R10) wird für jede Auflage mit der Grenzflächenpressung des Körpers oder der Scheibe darunter geprüft: Kopf oder Mutter auf Bauteil oder Scheibe, Scheibe auf Bauteil mit d_Wa = d_W + 1,6 · h_S nach Gl. (194), begrenzt durch den Außendurchmesser der Scheibe. Innen begrenzt die Auflage auf dem Bauteil D_Ki = max(d_h, d_ha) nach Gl. (129) mit der Fase d_ha an der Bohrung, einer Eingabe des Schraubentyps; derselbe Innendurchmesser geht in den Reibdurchmesser D_Km nach Gl. (128) ein. Im Montagezustand drückt F_Mzul nach (R10/1), im Betrieb nach (R10/2) die größte Vorspannkraft F_Vmax = F_Mzul − F_Z zuzüglich F_SAmax; die größere der beiden Pressungen bestimmt S_p. Beim überelastischen Anziehen gilt für beide nach (R10/3) 1,4 · F_MTab. Überelastisches Anziehen, streckgrenz- oder drehwinkelgesteuert nach Abschnitt 5.5.2.3, wird je Schraubentyp eingeschaltet: F_Mzul = F_MTab/ν, also (R7/2) mit ν = 1. R8 weist statt S_F die Vorspannkraft nach der ersten Belastung F_V1 nach Gl. (163) gegen F_Mmin nach, mit dem Verfestigungskoeffizienten k_v, k_τ = 0,5 und W_Ppl = π/12 · d_0³ nach Gl. (162); dazu die kleinste Vorspannkraft F_V1min nach Gl. (166) mit μ_Gmax und F_M0,2min und die kleinste Restklemmkraft F_KR1min = F_V1min − F_PA nach Gl. (164) gegen F_Kerf. F_KR1min geht in S_G und F_V1min in die Abhebegrenze ein; wird F_KR1min negativ, hebt die Trennfuge ab, und der Nachweis ist auch ohne geforderte Klemmkraft nicht erfüllt. Mit Schraubenkräften aus der FE-Rechnung sinken die Restklemmkräfte des Modells um das, was F_V1min unter der Vorspannkraft des Modells liegt. R13 entfällt. R11 gilt bei der Durchsteckschraubverbindung über die Festigkeitsklasse der genormten Mutter nach Abschnitt 5.5.5, bei der Einschraubverbindung über die Einschraubtiefe mit Zug- und Scherfestigkeit des ersten Körpers: Festigkeitsverhältnis R_S nach Gl. (199), erforderliche effektive Einschraubtiefe nach Gl. (210) bei kritischem Innengewinde und nach Gl. (213) bei kritischem Bolzengewinde, mit den Grenzmaßen der Paarung 6g/6H nach DIN ISO 965-1:2017-05, R_mmax = 1,2 · R_mmin, C_1 nach Gl. (201) aus dem Material um das Innengewinde (doppelter kleinster Randabstand, höchstens der kleinste Schraubenabstand) und dem Zuschlag 2 · P. Gl. (213) druckt als Umfang der Scherfläche π · d_min; gerechnet wird wie in Gl. (198) mit D_1, was die größere Einschraubtiefe ergibt. Ist bei einer Einschraubverbindung der Auflagedurchmesser D_St in der Trennfuge angegeben, werden die Platten wie in Beispiel B1 der Richtlinie als Durchsteckschraubverbindung mit d_Wm = (d_W + D_St)/2 gerechnet. Das Anziehdrehmoment rechnet mit dem Reibdurchmesser des gedrehten Teils. Exzentrische Verspannung und Belastung nach den Abschnitten 5.1.2.2, 5.3.1.3, 5.3.2 und 5.5.3 werden je Schraubentyp eingeschaltet. Eingabe sind der Abstand der Last von der Schraubenachse, die beiden Randabstände der Trennfuge in der Lastebene, ihre Breite quer dazu und ein Biegemoment M_B je Verschraubungsstelle, positiv, wenn es die Trennfuge wie F_A am Rand auf der Lastseite öffnet; daraus folgen s_sym nach Gl. (66), a und u nach Tabelle 4, c_T, A_D und I_BT = b · c_T³/12 nach Gl. (65); s_sym, A_D und I_BT lassen sich einzeln ersetzen. Liegt der Lochkreis konzentrisch zu runden Körpern, kommen die Randabstände aus dem Schnitt der Körper, die Breite aus der Teilung 2πr/n, der Abstand der Last aus der Mitte der Wand einer runden hohlen Anschlusskonstruktion und A_D sowie I_BT aus dem Kreisringausschnitt einer Schraube wie in Beispiel B5. Der Ersatz-Biegekörper hat die Form des Verformungskörpers von δ_P: Kegel nach Gl. (59), (69) und (70), Hülse nach Gl. (61) mit b ≤ D_A,Gr, zusammengesetzt nach Gl. (62) und (63), je Werkstoff ein Abschnitt. δ*_P und δ**_P nach Gl. (67), (68), (71) und (72), Φ*_en nach Gl. (91) und (92); F_Z rechnet mit dem zentrischen δ_P. M_B wirkt mit Φ*_m nach Gl. (98) als Schraubenzusatzkraft Φ*_m/s_sym · M_B nach Gl. (96), die in F_SAmax eingeht, und mindert die Entlastung der Trennfuge nach Gl. (102). Die Klemmkraft gegen Abheben F_KA nach (R2/3) mit dem Anteil von F_A und dem von M_B geht je Schraube in F_Kerf = max(F_KQ, F_KP + F_KA) ein. Die Axialkraft an der Abhebegrenze F_Aab nach Gl. (104) mit M_B wird mit der kleinsten Vorspannkraft F_Mzul/α_A − F_Z gegen F_Amax geprüft; öffnet M_B die Trennfuge schon allein, ist F_Aab negativ. R9 rechnet mit σ_SAb = (Φ*_en · F_A + Φ*_m/s_sym · M_B)/A_S + M_Sb/W_S nach Gl. (186), dem Zusatzbiegemoment M_Sb nach Gl. (184), β_P nach Gl. (187) und (189) mit Ī nach Gl. (64) und σ_ab nach (R9/2); ohne M_B ist das Gl. (188). R9 nimmt die Schraube, deren Spannung am weitesten schwankt. Drückt die Last eine Schraube, sinkt deren Kraft bei jedem Lastwechsel unter die Vorspannkraft; ihr Ausschlag zählt wie der einer gezogenen. Beide Spannungsanteile zählen mit ihrem Betrag; M_B wächst und fällt mit F_A. R8 rechnet nach Gl. (149) mit der Biegespannung M_Sbmax/W_b im Querschnitt A_0, W_b = π/32 · d_0³. Die Beispiele B4 und B5 lassen sie nach Gl. (150) weg; in B5 senkt sie S_F von 1,16 auf 1,12. Neben σ_SAb und S_D stehen zur Information dieselben Werte mit dem Spannungsdurchmesser d_S statt des Kerndurchmessers d_3 im freien Gewinde, gerechnet mit δ_S, β_S und Φ*_en dieser Schraube; nachgewiesen wird mit d_3. Überschreitet c_T den Gültigkeitsbereich G = h_min + d_W der Durchsteckschraubverbindung oder G' = 2 · d_W der Einschraubverbindung (Gl. (55)), meldet die Eingabeprüfung eine Warnung. Die exzentrischen Werte gelten für alle Schrauben eines Typs; mit Schraubenkräften aus der FE-Rechnung bleiben sie unberücksichtigt. Die Sicherheit gegen Gleiten S_G ist bis 1 nicht erfüllt (R12/4). Zwischen 1 und der erforderlichen Sicherheit S_G,erf, die bei der Verbindung eingestellt wird, meldet das Ergebnis eine Warnung, und das Gesamturteil lautet „erfüllt, aber unter der geforderten Mindestsicherheit“. Die Vorgabe ist 1,2, der übliche Wert bei ruhender Querlast nach R12; 1,8 ist dort für wechselnde Querlast genannt. Dieselbe Grenze gilt für die globale Sicherheit S_G,gl. R12 weist neben dem Gleiten den Überlastfall nach, in dem die Verbindung gleitet und die Schraube die Querkraft selbst trägt, und die Passschraube: Abscheren nach (R12/5) bis (R12/7) mit F_Qmax, der größten Querkraft einer Schraube des Typs, auf dem Querschnitt A_τ = π/4 · d_τ² in den Scherfugen nach Gl. (219). Liegt die Trennfuge im Schaft (Tiefe unter der Kopfauflage kleiner als l_1), ist d_τ der Durchmesser des Schafts dort: der Nenndurchmesser d, bei der Passschraube der Passschaft d_P, in einem Schaftabschnitt dessen Durchmesser, etwa der Zentrierbund; sonst gilt der Spannungsquerschnitt A_S. Die Schraube schert in so vielen Trennfugen ab, wie die Querkraft übertragen, q_F, höchstens in allen Trennfugen längs der Schraube; ihre Tragfähigkeit ist nach Abschnitt 5.5.6.1 die Summe der Tragfähigkeiten dieser Fugen, gezählt mit den kleinsten Querschnitten. τ_B = (τ_B/R_m) · R_m mit dem Scherfestigkeitsverhältnis nach Tabelle 7 und der Nennzugfestigkeit R_m,nom nach DIN EN ISO 898-1, wie Beispiel B2 mit 0,62 · 1000 MPa = 620 MPa. Sitzt eine Reihe von n_S Schrauben in Bohrungen der Reihe mittel nach ISO 273 mit großen Lagetoleranzen, mindert β_1 = 1,075 − 0,005 · n_S · e_1/d zwischen 0,75 und 1 nach Gl. (214) die Grenzabscherkraft; n_S und e_1 sind Eingaben des Schraubentyps. Erfüllt ist S_A = β_1 · τ_B/τ_Qmax ≥ 1,1. Erreichen F_Smax/F_Szul und F_Qmax/F_QzulS beide 0,25, gilt zusätzlich (F_Smax/F_Szul)² + (F_Qmax/F_QzulS)² ≤ 1 nach Gl. (221) mit F_QzulS = β_1 · A_τ · τ_B/1,1 nach Gl. (220). F_Szul übernimmt die Richtlinie aus ihrer Quelle [52] ohne eigene Gleichung; BoltJointCheck setzt die Fließkraft R_p0,2min · A_0 ein, die Grenze von R8. Lochleibung nach Gl. (222), ohne bleibende Verformung der Bohrungswand: Jeder verspannte Körper trägt F_Qmax auf der Länge seiner Dicke h mit d_τ und dem kleineren R_p0,2 aus Körper und Schraube; der Körper mit dem Innengewinde einer Einschraubverbindung zählt nicht. Erfüllt ist S_L = h · d_τ · R_p0,2/F_Qmax ≥ 1. Ist die Verbindung hoch vorgespannt und hält sie die Abstände e_0 bis e_3 ein, trägt die Bohrungswand nach Gl. (223) das 2,5-Fache, bei einem Randabstand von nur 1,5 · d_h oder einschnittig mit nur einer Schraube das 1,25-Fache; beides sind Eingaben des Schraubentyps. Die Passschraube wird je Schraubentyp eingeschaltet; ihr Schaft hat den Bohrungsdurchmesser d_h und geht so auch in δ_S ein. Thermische Vorspannkraftänderung nach (R4/2) und Gl. (118): Angezogen wird bei 20 °C; jeder Teil dehnt sich nach Gl. (114) mit seinem α_T und dem Unterschied seiner Betriebstemperatur zu 20 °C, die Schraube über die Klemmlänge l_K, jeder verspannte Körper über seine Dicke, eine Scheibe wie die Schraube. ΔF'_Vth = (α_S · ΔT_S · l_K − Σ α_i · ΔT_i · l_i)/D nach (R4/2) und Gl. (118) mit den Nachgiebigkeiten bei Betriebstemperatur D = δ_S · E_SRT/E_ST + δ_P · E_PRT/E_PT; δ_P · E_PRT/E_PT ist δ_P mit dem E-Modul jeder Schicht bei ihrer Temperatur. Sinken die E-Moduln, verliert die Verbindung nach Gl. (117) zusätzlich den Anteil 1 − (δ_S + δ_P)/D der Vorspannkraft bei Raumtemperatur F_VRT: ΔF_Vth = F_VRT · (1 − (δ_S + δ_P)/D) + ΔF'_Vth. Den E-Modul im Betrieb nimmt BoltJointCheck für einen Körper, dessen Werkstoffname einen Werkstoff aus Tabelle A10 nennt, aus dieser Tabelle, linear zwischen ihren Temperaturen; für jeden anderen Körper bleibt er wie bei 20 °C. Für die Schraube nimmt BoltJointCheck die Abnahme der warmfesten Vergütungsstähle 25CrMo4 bis 40CrMoV4-7 aus Tabelle A10, für nichtrostende Schrauben die von X5CrNi18-10, für X22CrMoV12-1, X6NiCrTiMoVB25-15-2 und NiCr20TiAl die ihrer eigenen Zeile. Tabelle A10 gilt für die Werkstoffe nach DIN EN 10269; für die Festigkeitsklassen und für 42CrMo4 ist das eine Annahme. TiAl6V4 steht nicht in der Tabelle, sein E-Modul bleibt wie bei 20 °C. Jeder dieser Werte lässt sich durch einen eigenen ersetzen. Relaxation ist nicht enthalten. ΔF_Vth nach Gl. (117) als Verlust geht in F_Mmin nach (R5/1) ein, genommen bei der Vorspannkraft, die nach dem Verlust noch F_Kerf + F_PA lässt. Mit F_VRT = F_Mzul/α_A − F_Z mindert der Verlust F_KRmin nach (R12/1) und die Abhebegrenze; als Gewinn erhöht es mit F_VRT = F_Mzul F_Smax nach (R8/1) und mit F_VRT = F_Mzul − F_Z die Flächenpressung nach (R10/2). Die FE-Rechnung beginnt mit der um den Verlust ΔF_Vth verminderten Vorspannkraft, ein Gewinn geht in R8 und R10 wie in der Modellrechnung ein; ΔF_Vth folgt dabei aus den Nachgiebigkeiten nach Blatt 1. Oberhalb von 35 °C zählen Körper und Scheiben in R10, in R11 und bei der Lochleibung mit ihren angegebenen Festigkeiten bei Betriebstemperatur. In R10 ist S_p dann der kleinere Wert aus p_G/p_Mmax bei Raumtemperatur und p_G,T/p_Bmax im Betrieb. Ohne Warmwert bleibt eine Prüfung, die mit dem Wert bei Raumtemperatur besteht, offen, und das Ergebnis nennt die mindestens nötige Festigkeit: für die Auflage p_Bmax, für das Innengewinde die kleinste Scherfestigkeit, mit der die vorhandene Einschraubtiefe reicht, für die Bohrungswand die nötige Dehngrenze. Bei einer Schraube außerhalb des Bereichs, für den ihre Festigkeit bekannt ist, und bei einem Körper unter −50 °C warnt die Eingabeprüfung. Kriechen und Relaxation sind nicht berücksichtigt; auf sie weist die Eingabeprüfung bei Aluminiumlegierungen ab 160 °C und bei Stählen ab 240 °C hin (Abschnitt 5.4.2.2). Nicht enthalten: exzentrische Werte und Betriebsmomente M_B aus den Momenten der Starrkörpermechanik; M_B ist eine Eingabe je Schraubentyp. Verbindungen nach Beginn des Abhebens (Abschnitt 5.3.3) rechnet die FE-Rechnung, siehe die Grenzen der Modellrechnung. |
| Schraubenreihe: Flansch als elastisch gebetteter Balken | VDI 2230 Blatt 2:2014-12, Abschnitt 6.4.5, für eine Schraubenreihe mit gleicher Teilung, einem Schraubentyp und Lasten an einem Ende der Reihe oder dahinter. Der Balken ist der rechteckige Körper über der Trennfuge; charakteristische Länge l_0 = (4 E I / (B b))^(1/4) mit der Bettungsziffer B = E / h_F, Längenverhältnis λ = n_S · t / l_0, Querkraftverlauf nach Gl. (53), Axialkraft je Schraube als Differenz des Querkraftverlaufs über eine Teilung. Gl. (54) wird mit Minuszeichen im Glied mit F_B gerechnet, weil nur so die Randbedingung Q(l) = F_B erfüllt ist. Die Tabelle nennt den empfohlenen Bereich für h_F, das Verhalten des Balkens (starr, biegend, wellenförmig) und zum Vergleich die Axialkräfte der Starrkörpermechanik. Gilt für Einschraubverbindungen und für Durchsteckschraubverbindungen ohne Abheben. Eine zur Trennfuge spiegelsymmetrische Durchsteckschraubverbindung teilt die Last wie eine Einschraubverbindung. Bei einer punktsymmetrischen, wahlweise unter „Lage der Teile zur Trennfuge“, wird das untere Teil am anderen Ende der Reihe belastet, die Kraft mit gleichem, das Moment mit umgekehrtem Vorzeichen; jede Schraube trägt den Mittelwert aus beiden Teilen, Abschnitt 6.4.5.2 mit Bild 34 bis 37. Das untere Teil hat dabei den Querschnitt des oberen, und das Versetzungsmoment der beiden Kraftangriffe bleibt wie in der Richtlinie unberücksichtigt. |
| Finite Elemente | Lastverteilung nach VDI 2230 Blatt 2:2014-12, Abschnitt 7, mit eigenem FE-Kern: elastisches Modell der verspannten Körper mit Kontakt in den Trennfugen und vorgespannten Schrauben, siehe Abschnitt „FE-Kern“. Die Berechnung ist beim Start ausgeschaltet und rechnet auch Schraubenfelder mit unterschiedlichen Nenndurchmessern. Der Einschraubennachweis läuft dann mit ihren Schraubenkräften. |

## Validierung

Die Tests rechnen die Beispiele B1 bis B5 aus VDI 2230 Blatt 1:2015-11, Anhang B, nach. Eingabe sind die Projektdateien in `samples/`.

Für jedes dieser Beispiele steht jeder gedruckte Wert in einer Vergleichstabelle mit zwei Ergebnissen von BoltJointCheck: der durchgehenden Rechnung der Projektdatei und derselben Gleichung, gespeist mit den Zahlen, die die Richtlinie vor diesem Schritt druckt, mit ihren Rundungen und Tabellenwerten. Diese Gleichung trifft den gedruckten Wert auf eine Einheit der letzten gedruckten Stelle. Ausnahmen sind Werte aus den Tabellen A1 und A2 und einzelne Druckwerte in B3, B4 und B5, die aus ihren eigenen gedruckten Eingaben nicht folgen; sie treffen auf 2 %. Je Beispiel bespricht eine Seite jede Abweichung der durchgehenden Rechnung, und ein Test hält die Tabelle der Seite mit der Rechnung gleich.

| Beispiel | Seite | Größte Abweichungen der durchgehenden Rechnung | Gesamturteil |
| --- | --- | --- | --- |
| B1, Zentralschraube M12 × 60 – 10.9 eines Hydraulikkolbens, Axialkraft 24,9 kN, Restklemmkraft 1000 N | [docs/validation/b1.md](docs/validation/b1.md) | n −1,1 % (Tabelle 2 stetig interpoliert statt gerundet), M_A +0,85 % (Tabelle A1), alle übrigen unter 0,7 % | erfüllt, wie in der Richtlinie |
| B2, Scheibenkupplung, 12 × M16 – 10.9, Querkraft aus Drehmoment | [docs/validation/b2.md](docs/validation/b2.md) | alle unter 0,5 %; die Bohrungsfase d_ha = 17,7 mm begrenzt A_p und D_Km wie in der Richtlinie | erfüllt, wie in der Richtlinie |
| B3, Schwungrad an der Kurbelwelle, Hohlschraube M27 × 2 – 8.8 als Zentralschraube, Einschraubverbindung, Torsionsmoment M_Y = 110 N·m durch Reibung | [docs/validation/b3.md](docs/validation/b3.md) | m_ges +25 % (Abschätzung der Richtlinie mit π · d_min und 1,2 · P, BoltJointCheck mit π · D_1max und 2 · P), δ_P +2,4 % (Druckwert mit E = 2,1 · 10⁵ gerechnet), S_p +1,6 % (Druck gerundet), alle übrigen unter 0,6 % | erfüllt, wie in der Richtlinie |
| B4, Pleuelverschraubung, Taillenschraube M8 – 12.9 mit Zentrierbund, drehwinkelgesteuert über die Streckgrenze angezogen, Durchsteckschraubverbindung, exzentrisch verspannt und belastet | [docs/validation/b4.md](docs/validation/b4.md) | S_D +1,4 % und σ_SAbo −1,1 % (gedrucktes l_ers = 65,98 mm nicht nachrechenbar, Gleichung ergibt 67,04 mm), S_G +1,0 % und F_KR1min +0,7 % (F_MTab bei μ_Gmax aus Tabelle A2), alle übrigen unter 0,2 % | erfüllt, wie in der Richtlinie; S_G = 1,13 unter der empfohlenen 1,2, wie in der Richtlinie, die solche Verbindungen dem Konstrukteur zur Abwägung überlässt; die Beispieldatei setzt S_G,erf = 1,0 |
| B5, Zylinderdeckel, 15 × M20 × 60 – 10.9, Einschraubverbindung, exzentrisch verspannt und belastet | [docs/validation/b5.md](docs/validation/b5.md) | m_eff +9,6 % (Gl. (210) mit C_1 = 0,88 der schmalen Zylinderwand statt Ablesung in Bild 37), δ_M −1,5 % (Druckwert nicht nachrechenbar), alle übrigen unter 1 % | erfüllt, wie in der Richtlinie |

Der Test `crates/bjc-app/tests/vdi_verdicts.rs` verlangt für B1 bis B5 das Gesamturteil der Richtlinie.

VDI 2230 Blatt 2 enthält zum gebetteten Biegebalken kein Zahlenbeispiel; dessen Tests prüfen Gleichgewicht, Randbedingungen, den Grenzfall des starren Balkens und die Zählrichtung der Reihe.

## FE-Kern

`crates/bjc-fem` rechnet die Verbindung als elastisches Modell mit Kontakt in den Trennfugen. Das Beispielprogramm `fem` rechnet eine Projektdatei und druckt das Ergebnis:

```
./dev run cargo run --release -p bjc-fem --example fem samples/flange-circle.bjc
```

| Teil | Modell |
| --- | --- |
| Körper | Zehn-Knoten-Tetraeder, je Körper der eigene Elastizitätsmodul und die eigene Querkontraktionszahl ν des Werkstoffs |
| Netz | Die Körper vernetzt der freie Tetraeder-Vernetzer, fein an den Schrauben und grob weit von ihnen entfernt; er folgt Senkungen, Ringnuten und Umrissen. Zwei Umrisse, deren Abstand unter einem Zehntel der größten Kantenlänge liegt, legt er zusammen; schließt das Netz nicht, versucht er es mit drei Zehnteln. Das Ergebnis nennt die größte Verschiebung, ab 0,5 mm als Warnung. An den Auflageringen von Kopf und Mutter zielt er auf Kanten von der Breite des Rings; schließt das Netz auch dann nicht, etwa an einem Ring, der bis auf Bruchteile eines Millimeters an einen Umriss reicht, vernetzt er die Verbindung noch einmal mit den gewöhnlichen Kanten. Lehnt er eine Verbindung mit Befund ab, übernimmt der schichtweise Vernetzer. Dieser legt einen gemeinsamen Grundriss für den ganzen Stapel und zieht ihn schichtweise in die Dicke. Die Umrisse einer Anschlusskonstruktion sind Zwangskanten dieses Grundrisses; sie wächst als weitere Schichten ihres Körpers aus dessen Außenseite und teilt mit ihm die Knoten der Fußebene, Körper und Konstruktion sind ein Teil ohne Fuge. Die grobe Stufe zielt auf 8 000 Knoten, die feine auf 45 000; vorgesehen sind höchstens 28 000 und 90 000. Jedes Knotenpaar einer Trennfuge gehört zu der Schraube, deren Achse ihm im Grundriss am nächsten liegt; aus der Pressung dieser Paare folgen Klemmkraft, F_PA und Restklemmkraft je Schraube. Hat eine Verbindung mit mehreren Schrauben auf der groben Stufe an einer Schraube weniger als 50 Knotenpaare in einer Trennfuge, vernetzt das Programm sie bis zu zweimal feiner, auf etwa 55 Paare und höchstens bis zur feinen Stufe, und nennt das in einem Hinweis; bleibt es unter 50, warnt es. Gemessen an allen Beispielen grob gegen fein: Unter 50 Paaren weichen F_A und F_KR je Schraube um bis zu 20 % ab, darüber um die 3 bis 10 %, die die grobe Stufe bei jeder Verbindung zeigt. Von den Beispielen trifft das nur B5 mit 15 Schrauben auf einem schmalen Fugenring: 40 statt 55 Paare, verfeinert 32 410 statt 25 362 Knoten, 21 statt 14 s, und F_A und F_KR weichen 8 statt 20 % von der feinen Stufe ab. Eine einzelne Schraube hat alle Paare für sich; dort verfeinert die grobe Stufe nicht. Umrisse, Bohrungen und Senkungen, die dicht nebeneinander verlaufen, werden zusammengelegt oder auf einen Mindestabstand gebracht; Außen- und Innenumriss einer hohlen Anschlusskonstruktion bleiben getrennt, so behält auch eine Wand, die dünner ist als dieser Abstand, ihre Dicke; ein Auflagering, den ein Körperrand oder eine Nachbarauflage schneidet, wird beschnitten vernetzt, und weicht seine Fläche um mehr als 3 % von der Eingabe ab, nennt das Ergebnis den vernetzten Anteil. Sich überdeckende Köpfe oder Muttern lehnt die FE-Rechnung mit Befund ab. Ein schmaler Steg zwischen einer Bohrung und einem Umriss bekommt in seiner Fläche, zwischen dem Bogen der Bohrung, der ihm zugewandt ist, und dem Umriss, und über die Höhe seines Körpers Kanten von der halben Stegbreite, mindestens einem Zehntel des Bohrungsdurchmessers; außerhalb werden die Kanten mit dem Abstand länger, so bleiben der übrige Körper und eine Anschlusskonstruktion, die aus ihm wächst, grob vernetzt. Jede Verbindung, die die Eingabeprüfung ohne Befund für die FE-Rechnung durchlässt, wird vernetzt. Dicke Körper über engen Stellen brauchen viele Schichten und können über der vorgesehenen Knotenzahl liegen; das Ergebnis nennt es. Einen Senkkegel vernetzt der schichtweise Vernetzer aus der glatten Bohrung des obersten Körpers: Das Netz erhält Knotenebenen in den Tiefen der beiden Ränder des Kegelrings und des Kegelendes, danach rücken die Knoten in einer Zone bis zum Radius d_2/2 + 0,75 · (d_2 − d_h)/2 radial nach außen, an der Bohrungswand auf den Kegel und nach außen linear abklingend. So entsteht ein echter Kegel mit dem Volumen der Senkung; ein Kegel, den diese Verschiebung nicht ohne Umklappen von Elementen erreicht, wird mit Befund abgelehnt. Der freie Tetraeder-Vernetzer geht ebenso von der glatten Bohrung aus: Die Bohrungswand im obersten Körper erhält Knotenreihen in den Tiefen des Kegelendes und der Ränder des Kegelrings, soweit eine Reihe mindestens ein Viertel der Kantenlänge von ihren Nachbarn und von der Oberseite entfernt liegt, und um den Kegel zielt das Netz auf Kanten von der Tiefe des Kegelrings. Nach der Verbesserung der Tetraeder rücken die Punkte mit derselben Abbildung auf den Kegel; klappt dabei ein Tetraeder um, übernimmt der schichtweise Vernetzer mit dem Befund „Senkkegel“. Beim Beispiel `countersunk-cover` trifft das grobe freie Netz mit 11 602 Knoten das feine schichtweise Netz mit 51 248 Knoten in δ_P auf 0,2 % und in F_SA auf 8 % der größten Zusatzkraft, das feine freie Netz mit 23 036 Knoten auf 3 % und 2 %; das grobe schichtweise Netz liegt in δ_P 11 % darunter. Senkkopf und Ringnut in einer Verbindung vernetzt der freie Vernetzer zusammen. Eine Ringnut vernetzt nur der freie Tetraeder-Vernetzer: Die Oberseite des Körpers lässt den Kreisring der Nut aus, ihr Grund ist eine eigene Fläche in der Nuttiefe, die Wände folgen den beiden Kreisen als Zylinder; um die Nut zielt das Netz auf Kanten von der kleineren der beiden Maße Breite und Tiefe. Der Körper darüber behält die Nutöffnung in seiner Unterseite, findet dort keine Partnerknoten und bildet über der Nut keine Kontaktpaare. Der schichtweise Vernetzer lehnt eine Nut mit dem Befund „Ringnut“ ab. Von 400 zufälligen Verbindungen, die die Eingabeprüfung annimmt, mit je einem groben und einem feinen Netz, bildet der freie Vernetzer 770 der 800 Netze (`cargo run --release -p bjc-fem --example free_share`). Die übrigen 30 lehnt er mit Befund ab, und der schichtweise Vernetzer übernimmt: 16 scheitern an der Rückgewinnung der Kanten in engen Keilen zwischen nahen Umrissen, 9 an der Knotengrenze, 4 an einer nicht geschlossenen Oberfläche und 1 an der Volumenprüfung. |
| Trennfuge | Federn zwischen den deckungsgleichen Knotenpaaren mit 2 · 10⁶ N/mm³; ein offenes Paar ist frei. Ein geschlossenes Paar folgt dem Reibgesetz von Coulomb mit der Reibungszahl der Trennfuge: Es haftet, bis der Schub μ · p erreicht, und gleitet darüber mit dem Schub μ · p gegen die Gleitrichtung. Der Schlupf unter Vorspannkraft geht in den Lastschritt ein. Ein Paar, das in einer Runde schließt, beginnt ohne Schub und folgt ab der nächsten Runde dem Reibgesetz. Kontakt- und Gleitzustand werden in Runden bestimmt, bis kein Paar mehr wechselt und die Schubspannungen das Reibgesetz auf 10⁻⁴ erfüllen, oder bis sich die Schnittgrößen jeder Schraube (bei der Volumenschraube F_SA, M_SA und die Schnittgrößen in der Mitte der Klemmlänge) sowie Klemmkraft, abgehobener und gleitender Flächenanteil jeder Trennfuge zwischen zwei Runden um weniger als 1 % ändern, mindestens um weniger als 1 N oder 1 N·mm, und die Zahl der wechselnden Paare nicht wächst; ein Hinweis im Ergebnis nennt diesen Fall. Jede Runde ist eine Faktorisierung, höchstens 40 je Lastschritt. Stellt sich der Gleitzustand nicht ein, rechnet der FE-Kern mit haftender Trennfuge und weist das im Ergebnis aus |
| Schraube | Kette aus Balken und Endfedern zwischen zwei Bezugspunkten (Blatt 2, 7.2.2.4): Schaft und freies Gewinde als Balken über die Klemmlänge mit ihren Querschnitten (Gewindekern d_3 im freien Gewinde), Kopf, eingeschraubter Gewindekern und Mutter- bzw. Einschraubbereich als Federn mit den Ersatzlängen l_SK, l_G und l_M. Längsnachgiebigkeit δ_S und Biegenachgiebigkeit β_S der Kette sind die Werte von Blatt 1, Gl. (19) bis (34); ein Test prüft beide. Bei Einschraubverbindungen fehlt der Kette der Längsanteil von l_M: Das Netz bildet den Grundkörper um das Gewinde selbst ab, und der Fußpunkt folgt der Wand der Gewindebohrung. Gegen eine Vergleichsrechnung mit geschnittenem Gewinde (`check_thread.py`) liegen Schraube und Platten zusammen damit 2 bis 3 % zu steif, mit l_M 6 bis 10 % zu weich. Den Biegeanteil von l_M behält die Kette; ohne ihn läge das Biegemoment am Flansch der Vergleichsrechnung 21 % über deren Wert. Schub folgt der Fläche, Torsion dem polaren Flächenmoment jedes Stücks. Der Kopfpunkt folgt verteilend dem Auflagering unter dem Kopf, beim Senkkopf den Knoten der Kegelfläche zwischen den Rändern des Kegelrings mit dem Bezugspunkt in deren mittlerer Tiefe; die Kopplung leitet die Schraubenkraft achsparallel ein, die Keilwirkung des Kegels quer zur Achse bildet sie nicht ab. Der Fußpunkt folgt verteilend dem Mutterauflagering oder der ganzen Wand der Gewindebohrung über die Einschraublänge, mit dem Bezugspunkt an deren oberem Ende. In den FE-Einstellungen lassen sich beide Enden starr koppeln |
| Volumenschraube | Wahlweise Modellklasse III nach Blatt 2, 7.2.2.5: Kopf als Zylinder d_W × k (k nach ISO 4014 bzw. k = d nach ISO 4762), ein Senkkopf als Kegel des Senkkegels bis zu seiner Oberseite, Schaft mit d, freies Gewinde mit einem Ersatzdurchmesser (voreingestellt d_3, wahlweise d_S oder d), eingeschraubtes Gewinde und Mutter (m nach ISO 4032) als strukturiertes Tetraedernetz mit 8 (grob) bzw. 16 (fein) Elementen am Umfang. Die Zellen zwischen zwei Ringen wechseln ihre Diagonale von Zelle zu Zelle: Das Netz ist spiegelsymmetrisch zu jeder Ebene durch die Achse und eine Speiche, eine Axialkraft biegt es nicht, und es ist je Schraube so gedreht, dass eine Speiche von der Mitte aller Schrauben weg zeigt. Symmetrisch liegende Schrauben haben so dasselbe Netz. Ein Ring des Netzes liegt am Bohrungsradius und begrenzt die Auflageflächen; an Kopf- und Mutterauflage beginnen die Knotenebenen mit d/12 und wachsen auf d/4, weil die Kraft dort von der Achse in die Platten umlenkt. Kopf- und Mutterauflage sowie das eingeschraubte Gewinde hängen über Federn Knoten auf Fläche an den Bauteilflächen, mit zehnfacher Kontaktsteifigkeit. Die Federn übertragen Kraft und Moment vollständig, auch wo ein Knoten der Schraube neben der Bauteilfläche liegt wie der Gewindekern in der Bohrung: Sie folgen dort der Verschiebung, die das Element hinter der Fläche bis zum Knoten fortsetzt. Ihre Steifigkeit beeinflusst das Ergebnis kaum: Am M12 zwischen zwei Platten senken zehn- und hundertmal steifere Federn δ_S um 0,1 %. Die Nachgiebigkeit des eingeschraubten Gewindes kommt nach Blatt 2, 7.3.1.3, aus Blatt 1: Unter Vorspannkraft misst das Modell, wie weit der Kern in der Ebene, in der die Klemmlänge beginnt, gegen den Auflagering dort nachgibt; was ihm gegen δ_G + δ_M nach Blatt 1 fehlt, tragen die Federn des Schnitts längs der Achse unter den Betriebslasten. Die Biegung bleibt beim Modell. δ_S der Volumenschraube trifft Blatt 1 damit am M12 mit Mutter auf +1,3 %, im Einschraubgewinde auf +3,7 %; mit fest verbundenem Gewinde, wie es das Beispielprogramm `fem` mit `bare-thread` rechnet, liegt sie 7 und 18 % darunter. Die Auflagen hängen in beide Richtungen, mit je halber Steifigkeit: die Knoten der Schraube an den Flächen der Platten und die Knoten der Platten an den Auflageflächen der Schraube. So bestimmt keines der beiden Netze allein, wie steif die Auflage ist; mit fest verbundenem Gewinde wie dort liegen grobes und feines Netz gegen `check_solid.py` höchstens 0,5 % auseinander. Wahlweise liegen Kopf und Mutter mit Kontakt und Reibung μ_K auf. Im Durchgangsloch hat die Schraube Spiel. Die Vorspannkraft wirkt in Schritt 1 in einem Schnitt in der Mitte der Klemmlänge, der Biegung und Querkraft überträgt und nur längs der Achse frei ist (Blatt 2, 7.2.2.2); Schritt 2 schließt den Schnitt mit der erreichten Verkürzung. F_SA und M_SA sind Schnittkräfte aus den Knotenkräften der Elemente; M_SA ist der größte Wert zwischen Gewinde und Kopf, M_Sb der in der Mitte |
| Vorspannung | F_Vmin = F_Mzul / α_A − F_Z des Schraubentyps (Blatt 2, 7.4, R2), bei Temperaturen abseits von 20 °C vermindert um einen Verlust ΔF_Vth, oder der Wert aus `[joint.fem]`. Schritt 1 zieht die Bezugspunkte jeder Schraube mit der Vorspannkraft zusammen, wobei der Balken ohne seine Axialsteifigkeit eingesetzt ist: Er ist nur längs der Achse frei (Blatt 2, 7.2.2.2). Schritt 2 setzt die ganzen Balken ein und bringt die Betriebslasten auf |
| Lagerung und Lasten | Eine Fläche eines Körpers ist festgehalten, eine Fläche eines anderen Körpers folgt starr einem Bezugspunkt, an dem die Lasten der Verbindung angreifen; ohne Angabe die Unterseite des ersten und die Oberseite des letzten Körpers. Trägt der letzte Körper oder ein nicht gehaltener erster Körper eine Anschlusskonstruktion, greifen die Lasten ohne Angabe an ihrer Stirnfläche an. Die Unter- und Oberseite eines Körpers mit Anschlusskonstruktion umfasst nur den freien Teil neben ihr. Ohne Unterbinden der Querschnittsänderung hält die Fläche nur entlang ihrer Oberfläche: Eine runde Mantelfläche ist in Achs- und Umfangsrichtung gehalten und dehnt sich radial, jeder ihrer Knoten bekommt dafür ein eigenes Achsensystem aus radialer, axialer und Umfangsrichtung; eine rechteckige Mantelfläche ist je Seite entlang der Seite und axial gehalten, an den Ecken in beiden Richtungen der Ebene; eine Unter-, Ober- oder Stirnfläche ist axial gehalten und in ihrer Ebene nur an zwei Knoten gegen Verschieben und Verdrehen |

Ergebnis je Schraube sind Vorspannkraft, Schraubenkraft unter Last, Schraubenzusatzkraft F_SA, Zusatzbiegemoment M_SA als größter Wert längs der Schraube und in der Mitte der Klemmlänge, Biegemoment unter Vorspannung allein M_V, Querkraft, Änderung der Plattenkraft F_PA, Restklemmkraft F_KR und Sicherheit gegen Gleiten S_G; je Trennfuge Klemmkraft, abgehobener Flächenanteil, größte Pressung und die Summe der Schubkräfte in der Fuge. F_PA und F_KR sammeln die Pressung der Trennfuge um jede Schraube: Jedes Knotenpaar zählt zur Schraube, deren Achse ihm im Grundriss am nächsten liegt; bei mehreren Trennfugen gilt die mit der kleinsten Restklemmkraft. Dazu kommt das größte Biegemoment unter Vorspannung allein M_V: Die Schraube biegt sich schon beim Anziehen mit, wenn sich ihre Auflagen neigen. Unterschiedliche Nenndurchmesser in einem Schraubenfeld werden gerechnet.

Vergleich mit geschlossenen Lösungen und mit der FE-Vergleichsrechnung des folgenden Abschnitts; gegen die Vergleichsrechnung steht die Schraube als glatter Zylinder über die Klemmlänge:

| Fall | FE-Kern | Vergleich | Abweichung |
| --- | --- | --- | --- |
| Hülsenverbindung M10, F_SA / F_A | 0,482 | 0,480 | +0,4 % |
| Hülsenverbindung M10 mit δ_S der Richtlinie, F_SA / F_A | 0,377 | Φ_K = 0,382 | −1,2 % |
| Hülsenverbindung M10, Querkraft 6000 N über der Haftgrenze: Schubkraft der Trennfuge | 2404 N | μ · F_K = 2400 N | +0,2 % |
| Flansch ohne Rohr, F_SA an S-1, grobes Netz | 199 N | 211 N | −6 % |
| Flansch ohne Rohr, F_SA an S-1, feines Netz | 205 N | 211 N | −3 % |
| Flansch ohne Rohr, F_SA an S-2, feines Netz | 108 N | 118 N | −9 % |
| Flansch ohne Rohr, F_SA an S-3, S-4 und S-5, feines Netz | −7 N, 28 N, 52 N | 2 N, 20 N, 34 N | höchstens 18 N |
| Freie Platten M12, D_A = 120 mm, δ_P, verteilend, grobes / feines Netz | 0,703 / 0,696 · 10⁻⁶ mm/N | 0,693 · 10⁻⁶ mm/N | +1,4 % / +0,4 % |
| dieselben, starr gekoppelt | 0,520 / 0,522 · 10⁻⁶ mm/N | 0,549 · 10⁻⁶ mm/N | −5,3 % / −4,8 % |
| dieselben mit D_A = 40 mm, verteilend | 0,743 / 0,738 · 10⁻⁶ mm/N | 0,741 · 10⁻⁶ mm/N | +0,3 % / −0,4 % |
| dieselben mit D_A = 40 mm, starr gekoppelt | 0,563 / 0,563 · 10⁻⁶ mm/N | 0,587 · 10⁻⁶ mm/N | −4,1 % |
| dieselben mit D_A = 120 mm und Fase d_ha = 15 mm, verteilend | 0,654 / 0,651 · 10⁻⁶ mm/N | 0,662 · 10⁻⁶ mm/N | −1,3 % / −1,6 % |

Auf der abhebenden Seite (S-1 und S-2) trifft der FE-Kern die Vergleichsrechnung auf 3 bis 9 %. Auf der Seite, die das Moment zusammendrückt (S-3 bis S-5), sind die Zusatzkräfte klein, und er weicht um bis zu 18 N von ihr ab. Die Schraubenmodelle unterscheiden sich: Der Zylinder des FE-Kerns reicht über die Klemmlänge zwischen den beiden Auflageringen, die Vollkörperschraube der Vergleichsrechnung hat einen Kopf und einen Gewindebereich, die sich verformen. Mit der Schraubennachgiebigkeit δ_S nach Blatt 1 ergibt der FE-Kern am Flansch 151 N an S-1 und 81 N an S-2 (grobes Netz); die Vergleichsrechnung liegt nahe beim Zylinder. Die Reibung der Trennfuge bestimmt das Ergebnis mit: Eine haftende Trennfuge ergibt mit dem Zylinder 128 N an S-1, eine reibungsfreie 241 N. Kontakt unter den Köpfen bildet der FE-Kern hier nicht ab.

Die freien Platten rechnet der FE-Kern wie in jeder Verbindung in einer eigenen Rechnung unter Vorspannkraft (Abschnitt „FE-Rechnung im Programm“), die Vergleichsrechnung ist `check_plates.py`. An den Auflageringen zielt das Netz auf Kanten von der Breite des Rings, von der Bohrung oder ihrer Fase bis d_W. Ohne diese Verfeinerung liegt δ_P auf dem groben Netz 11 % (verteilend) bis 20 % (starr) unter der Vergleichsrechnung. Mit Kanten von der halben Ringbreite bleibt die verteilende Kopplung gleich, die starre rückt auf 2 % heran, bei bis zu zehnfacher Rechenzeit der Beispiele.

Biegemoment längs der Schraube: Die FE-Vergleichsrechnung bildet die Schraube als glatten Zylinder mit dem Nenndurchmesser ab, das Gewinde über die Einschraublänge mit der Bohrung verbunden, und liest das Moment in drei Schnitten: 0,5 · d über der Gewindebohrung, in der Mitte der Klemmlänge und 0,5 · d unter dem Kopf. Zusatzbiegemoment in N·mm der höchstbelasteten Schraube, feine Netze, am Flansch mit der Vorspannkraft der Vergleichsrechnung (10 959 N):

| Verbindung | Vergleichsrechnung | FE-Kern, Schraube nach Blatt 1 | FE-Kern, Zylinder mit Endfedern | FE-Kern, Volumenschraube d_3 | FE-Kern, Volumenschraube d |
| --- | --- | --- | --- | --- | --- |
| Flansch 8 × M6 × 40 auf Lochkreis 180 mit Rohr, Gewinde / Mitte / Kopf | 406 / 161 / 85 | 178 / 52 / 75 | 357 / 138 / 81 | 204 / 68 / 68 | 415 / 167 / 80 |

In beiden Modellen verläuft das Moment linear längs der Schraube, sein Anstieg ist die Querkraft. Mit der Schraube als Zylinder liegt der FE-Kern am Flansch am Gewinde 12 %, in der Mitte 14 % und am Kopf 5 % unter der Vergleichsrechnung. Vollschrauben-Modelle entsprechen dieser Wahl, die das Beispielprogramm `fem` mit `cylinder-ends` rechnet: Zylinder mit Nenndurchmesser über die Klemmlänge und die Endfedern des Kopfs und des Einschraubbereichs nach Blatt 1. Der Nachweis rechnet mit der Schraube nach Blatt 1. Deren Biegenachgiebigkeit β_S ist größer, weil Blatt 1 das freie Gewinde und den eingeschraubten Gewindekern mit dem Kerndurchmesser d_3 rechnet: Beim M6 × 40 mit 16 mm Schaft und 8 mm freiem Gewinde ist E · β_S = 0,752 mm⁻³ gegen 0,493 mm⁻³ beim Zylinder mit denselben Endfedern (+52 %), beim M4 × 20 mit Gewinde bis zum Kopf 3,16 gegen 1,35 mm⁻³ (+135 %). Das Moment sinkt stärker als im Verhältnis von β_S, weil mit der Biegesteifigkeit auch die Quersteifigkeit der Schraube und damit die Querkraft sinkt. Die Abweichung ist ein Unterschied der Schraubenmodelle, nicht der Kopplung. Die FE-Rechnung eines veröffentlichten Flanschs mit vier Durchsteckschrauben M20 (Okorn et al., Metals 11 (2021) 449) zeigt dasselbe: Biegespannung im Gewindeschnitt 10 mm über der Mutter 11,2 und 1,8 MPa (weiche und harte Einlage), der FE-Kern mit der Schraube nach Blatt 1 8,2 und 1,2 MPa, mit dem Zylinder 11,8 und 1,8 MPa. F_SA ändert sich mit dem Schraubenmodell weniger: am Flansch 197 N nach Blatt 1, 226 N mit dem Zylinder, 258 N in der Vergleichsrechnung.

Die Volumenschraube liest das Moment in denselben drei Schnitten. Mit dem Nenndurchmesser im freien Gewinde ist sie derselbe glatte Zylinder wie in der Vergleichsrechnung: Am Flansch liegt sie am Gewinde 2 % und in der Mitte 4 % darüber, am Kopf 6 % darunter. Mit dem Kerndurchmesser d_3, der Vorgabe nach Blatt 1 und Blatt 2, liegt sie nahe der Schraube nach Blatt 1. Der Ersatzdurchmesser des freien Gewindes macht von d_3 bis d etwa den Faktor 2 im Moment aus und ist damit die größte Unsicherheit des Moments. F_SA der höchstbelasteten Schraube in N, feine Netze; die Volumenschraube trägt die Nachgiebigkeit des eingeschraubten Gewindes nach Blatt 1, mit fest verbundenem Gewinde ergibt sie 250 und 281 N:

| Verbindung | Vergleichsrechnung | Schraube nach Blatt 1 | Zylinder mit Endfedern | Volumenschraube d_3 | Volumenschraube d |
| --- | --- | --- | --- | --- | --- |
| Flansch 8 × M6 × 40, Schraube S-1 | 258 | 197 | 226 | 229 | 247 |

Rechenaufwand am Flansch mit 8 × M6, Release-Build, 8 Threads:

| Schraubenmodell | Netz | Knoten | Kontaktrunden | Rechenzeit |
| --- | --- | --- | --- | --- |
| Kette nach Blatt 1 | grob | 33 527 | 5 / 10 | 14 s |
| Volumenschraube d_3 | grob | 56 903 | 5 / 9 | 12 s |
| Kette nach Blatt 1 | fein | 83 615 | 6 / 10 | 61 s |
| Volumenschraube d_3 | fein | 142 319 | 4 / 11 | 49 s |

Große Modelle ab etwa einer Million Unbekannten verbringen die meiste Zeit in der
Zerlegung der Steifigkeitsmatrix. Findet BoltJointCheck eine AMD-Grafikkarte mit ROCm
beziehungsweise HIP SDK oder eine NVIDIA-Karte mit CUDA, rechnet sie die großen
Blöcke in einfacher Genauigkeit; eine Nachrechnung in doppelter Genauigkeit
stellt das genaue Ergebnis wieder her. Die Option „FP32-Zerlegung auf dem
Prozessor“ tut dasselbe auf dem Prozessor. Ein Rohrflansch mit 1,05 Millionen
Unbekannten und 14 Kontaktrunden, Gesamtzeit mit fem-contact 0.6.2:

| Threads | Prozessor | FP32 auf dem Prozessor | Grafikkarte Radeon AI PRO R9700 |
| --- | --- | --- | --- |
| 2 | 797 s | 532 s | 311 s |
| 4 | 450 s | 348 s | 310 s |
| 8 | 286 s | 278 s | 316 s |

Alle Ergebnisse stimmen in allen Varianten in jeder ausgegebenen Stelle überein.
Den größten Gewinn haben Rechner mit wenigen Kernen; mit acht schnellen Kernen
ist der Prozessor allein so schnell wie mit FP32-Zerlegung und schneller als mit
der Karte. Bei 726 000 Unbekannten war der Prozessor allein auf beiden
Testrechnern am schnellsten: auf dem Ryzen 7 5800XT 135 s, mit FP32-Zerlegung
156 s, mit der Radeon AI PRO R9700 166 s; auf einem Ryzen 7 5800X3D 193 s, 210 s
und mit einer Radeon RX 7600 XT 237 s. Die Nachrechnung kostet dort mehr, als die
einfache Genauigkeit spart. Die FP32-Zerlegung ist deshalb nicht voreingestellt;
was ein Rechner gewinnt, zeigt der Leistungstest.

Welche Einstellung ein Rechner am besten nutzt, misst der **Leistungstest** in den
Einstellungen. Er rechnet das Beispiel „Flanschdeckel mit Kreismuster“ mit
Volumenschraube und feinem Netz, rund 370 000 Unbekannte, zweimal auf dem
Prozessor: einmal zum Aufwärmen und einmal als Grundwert des Rechners. Bis zu
dieser Größe greifen FP32-Zerlegung und Karte nicht ein; alle Beispiele rechnen
mit jeder Einstellung bitgleich und gleich schnell. Die Wahl entscheidet daher
dasselbe Beispiel mit feinerem Netz fern der Schrauben, rund 730 000 Unbekannte
und 9 GB Arbeitsspeicher; auf Rechnern mit weniger als 12 GB entfällt es. Jeder
Lauf hat einen eigenen Prozess: der Prozessor in doppelter
Genauigkeit ist die Referenz, dazu kommen die FP32-Zerlegung und, wenn eine Karte
gefunden ist, die Karte mit und ohne FP32-Zerlegung sowie mit halb so vielen
Threads.
Nach höchstens 55 Minuten legt er einen Textbericht in den Ordner `BoltJointCheck` der
Dokumente. Der Bericht nennt Betriebssystem, Prozessor, Arbeitsspeicher und
Grafikkarten mit Treiber, jede bei der Kartensuche versuchte Bibliothek mit der
Antwort des Systems, die Zeiten jedes Laufs, die Abweichung der
Schraubenergebnisse von der Referenz und die schnellste Einstellung mit gleichen
Ergebnissen; diese lässt sich in den Einstellungen mit einem Klick übernehmen.
`boltjointcheck --speed-test` startet denselben Test ohne Fenster.

Die Volumenschraube braucht rund 70 % mehr Knoten. Die Kontaktpaare der Trennfuge kommen mit ihr in ebenso vielen Runden zur Ruhe. Sie rechnet trotzdem schneller als die Kette, weil sie ihre Nachgiebigkeit gegen die Platten des Modells misst und die eigene Rechnung an freien Platten entfällt.

F_PA und F_KR folgen aus der Pressung der Trennfuge. Wo eine Kraft F_A je Schraube bekannt ist, gilt F_SA + F_PA ≈ F_A: Am Flansch mit vier M20 sind es 0,353 + 13,34 = 13,69 kN bei F_A = 13,68 kN (feines Netz).

Der Flansch der Beispieldatei trägt unter dem Innenflansch ein Rohr (Außendurchmesser 220, Wanddicke 12, Höhe 30), das Moment greift an dessen Stirnfläche an. Mit δ_S nach Blatt 1 und der kleinsten Vorspannkraft im Betrieb, gemessen im Release-Build mit 8 Threads:

| Fall | Netz | Knoten | Kontaktrunden | Rechenzeit | F_SA an S-1 |
| --- | --- | --- | --- | --- | --- |
| mit Rohr, Moment am Rohrende | grob | 33 527 | 5 / 10 | 14 s | 242 N |
| mit Rohr, Moment am Rohrende | fein | 83 615 | 6 / 10 | 61 s | 247 N |
| ohne Rohr, Moment an der Unterseite des Innenflanschs | grob | 31 434 | 5 / 9 | 13 s | 194 N |
| ohne Rohr, Moment an der Unterseite des Innenflanschs | fein | 79 621 | 6 / 9 | 55 s | 196 N |

Das Rohr steht außerhalb des Lochkreises: Seine Wand zieht den Flansch jenseits der Schrauben auf, die Schrauben übernehmen einen größeren Teil des Moments. Greift das Moment mit Rohr am freien Teil der Unterseite zwischen Bohrung und Rohr an, sind es auf dem groben Netz 214 N. Die Vergleichsrechnung zeigt mit dem Rohr denselben Anstieg, von 197 N auf 243 N (grobe Netze).

Der Blindflansch der Beispieldatei ist an seiner Außenfläche gehalten. Darf diese Fläche ihren Querschnitt ändern, hält sie nur axial und in Umfangsrichtung; der Rand des Blindflanschs kann sich radial verschieben und verkippen und lagert ihn wie einen gelenkig gestützten Plattenrand statt eines eingespannten. F_SA an S-1 steigt dann von 242 N auf 883 N (grob) und von 247 N auf 905 N (fein), das Zusatzbiegemoment von 230 auf 411 N·mm (grob). Die Einstellung passt, wenn die anschließende Konstruktion den Rand nur abstützt, etwa ein Deckel auf einem Rohr, dessen Wand sich radial mitbewegt; ein starrer Rahmen um den Rand gehört zur Vorgabe.

### FE-Rechnung im Programm

Die Lastverteilung auf die Schrauben kommt aus einem von zwei Verfahren, gewählt unter **Berechnungen**: aus der Modellrechnung (Starrkörpermechanik, VDI 2230 Blatt 2, 6.3.1) oder aus der FE-Rechnung (Blatt 2, Abschnitt 7). Beide enden gleich: Je Schraubentyp wird die höchstbelastete Schraube bestimmt und nach Blatt 1 nachgewiesen. Ergebnisansicht und Protokoll folgen dieser Reihe: Eingaben, Lastverteilung des gewählten Verfahrens, Einschraubennachweis mit dessen Kräften.

Neben dem gewählten Verfahren lässt sich für eine Schraubenreihe das Balkenmodell zuschalten („Schraubenreihe: Flansch als elastisch gebetteter Balken“, Blatt 2, 6.4.5): Der Flansch über der Reihe ist ein Balken, die Schrauben tragen ihn wie Federn. Es liefert nur die Axialkräfte, zum Vergleich mit denen der Starrkörpermechanik; Querkräfte und Einschraubennachweis bleiben beim gewählten Verfahren. Deshalb ist es ein eigener Schalter unter der Wahl der Lastverteilung und keine dritte Möglichkeit darin. Wählbar ist es nur, wenn alle Schrauben auf einer Geraden mit gleichen Abständen liegen; sonst ist der Schalter ausgegraut, sein Hinweis nennt den Grund (Lochkreis, Raster, ungleiche Abstände, keine Gerade, einzelne Schraube), und die Rechnung läuft nicht. Die gespeicherte Wahl bleibt in der Projektdatei und gilt wieder, sobald die Schrauben eine Reihe bilden.

Deckt die Modellrechnung eine Verbindung nicht ab, rechnet die FE-Rechnung die Lastverteilung: Die Modellrechnung lässt sich dann nicht wählen, ein Hinweis unter der Auswahl und in den Hinweisen des FE-Ergebnisses nennt jeden Grund. Der Einschraubennachweis nach Blatt 1 läuft mit den Schraubenkräften der FE-Rechnung. Außerhalb der Modellrechnung liegt eine Verbindung

- mit Schrauben unterschiedlicher Nenndurchmesser: Die Schraubenkräfte der Starrkörpermechanik gelten nur für gleiche Nenndurchmesser (Blatt 2, 6.3.1.1);
- mit einem Moment, gegen das die Schrauben als Punktlager keinen Hebelarm haben, etwa einem Kippmoment auf eine einzelne Schraube oder um die Linie einer Schraubenreihe: Dieses Moment trägt die Trennfuge, die das Starrkörpermodell nicht kennt (Blatt 2, 5.2), es sei denn, die Verbindung kippt wahlweise um die Kante der Trennfuge;
- mit einem Senkkopf: Für den Kopf im Senkkegel hat Blatt 1 keinen Verformungskörper, das Kraftverhältnis beruht auf Annahmen außerhalb VDI 2230; das FE-Modell vernetzt den Kegel;
- mit einer Ringnut in einer Trennfuge: Für eine Trennfuge mit Aussparung hat VDI 2230 kein Modell; das FE-Modell vernetzt die Nut, der Körper darüber überbrückt sie ohne Kontakt, und die tragende Fläche der Trennfuge wird um die Nut kleiner;
- mit exzentrischer Verspannung, deren Trennfugenbreite c_T die Grenze G der Durchsteckschraubverbindung oder G' der Einschraubverbindung überschreitet (Blatt 1, Gl. (55)): Blatt 2, Abschnitt 7, nennt diese Grenze als Anwendungsgrenze des analytischen Modells, die die FE-Rechnung aufhebt;
- mit Abhebung der Trennfuge: Die größte Axialkraft F_Amax einer Schraube übersteigt die Axialkraft an der Abhebegrenze F_Aab, berechnet mit der kleinsten Vorspannkraft im Betrieb F_V = F_Mzul/α_A − F_Z, bei überelastischem Anziehen mit F_V1min. Zentrisch gilt F_Aab = F_V/(1 − Φ) nach Blatt 1, Gl. (87), mit dem Kraftverhältnis der Entlastung der Trennfuge; das ist zugleich der Punkt, an dem die Restklemmkraft F_KR nach (R12/1) null wird. Exzentrisch gilt F_Aab nach Gl. (104) mit dem Biegemoment M_B der Verschraubungsstelle. Jenseits der Abhebegrenze wächst die Schraubenzusatzkraft progressiv, die linearen Beziehungen von Blatt 1 gelten nicht mehr (Blatt 1, 5.3.3). Dieses Kriterium wird nur geprüft, wenn kein anderer Grund vorliegt, denn es braucht den Nachweis der Modellrechnung.

Eine Anschlusskonstruktion allein ist kein Grund: Die Starrkörpermechanik rechnet mit den Angriffspunkten der Lasten, und der exzentrische Einschraubennachweis nimmt die Wand einer runden hohlen Konstruktion als Linie der Last.

Der Eingabeabschnitt **Finite Elemente** steht unter **Berechnungen** und öffnet sich, sobald dort die FE-Rechnung gewählt ist; solange sie nicht gewählt ist, bleibt er zu. Er legt fest, welche Fläche welches Körpers gehalten ist und ob sie dabei ihren Querschnitt ändern darf, an welcher Fläche die Lasten angreifen, die Netzstufe (grob oder fein), das Schraubenmodell, die Kopplung von Kopf und Mutter und auf Wunsch die Vorspannkraft je Schraube. Das Schraubenmodell ist voreingestellt die Kette nach VDI 2230 Blatt 1, mit der auch der Nachweis rechnet. Wahlweise ist die Schraube eine Volumenschraube der Modellklasse III (Abschnitt „FE-Kern“) mit eigenen Einstellungen für den Ersatzdurchmesser des freien Gewindes, die Auflage von Kopf und Mutter, die Kopfhöhe und die Elemente am Umfang, oder ein Vollzylinder mit dem Nenndurchmesser über die Klemmlänge und den Endfedern von Kopf und Einschraubbereich nach Blatt 1, wie das Beispielprogramm `fem` mit `cylinder-ends`: biegesteifer, für den Vergleich mit FE-Modellen mit Vollschrauben und beim Zusatzbiegemoment auf der sicheren Seite (Zahlen im Abschnitt „FE-Kern“). Kopf und Mutter, ohne Mutter das Gewindeende, hängen voreingestellt verteilend an ihren Auflageringen: Der Ring darf sich verformen, das Schraubenende folgt seiner mittleren Bewegung. Die Plattennachgiebigkeit des Modells misst eine eigene Rechnung an frei liegenden Platten, nur unter Vorspannkraft, wie Blatt 1 sie annimmt: Drei Knoten der untersten Fläche halten die Verbindung statisch bestimmt und nehmen keine Kraft auf. Die gehaltene Fläche und die starr gekoppelte Lastfläche der eigentlichen Rechnung würden die Platten an den Schrauben versteifen. Mit verteilender Kopplung trifft diese Rechnung die Vergleichsrechnung freier Platten auf 2 % (Abschnitt „FE-Kern“). Der Wert nach Blatt 1 liegt näher an einer starren Auflage: Bei D_A = 120 mm liegt die Vergleichsrechnung mit starren Ringen 1 % über Blatt 1, mit gleichmäßiger Pressung 28 %. Bei Durchsteckschrauben liegt das Modell deshalb 8 bis 22 % über Blatt 1 (Schraubenfeld, B4, B2). Bei Einschraubverbindungen misst es bis zur Wand des Gewindes im ersten Körper und zählt dessen Verformung um das eingeschraubte Gewinde zu den Platten; Blatt 1 rechnet diesen Bereich mit l_M der Schraube zu, und die Kette des Modells lässt den Längsanteil von l_M deshalb weg. Dort liegt das Modell 9 bis 78 % über Blatt 1 (Senkdeckel, Flansch, B5, Schraubenreihe, B1, B3), die Schraube um den Anteil von l_M darunter; die Summe δ_S + δ_P trifft an einer M12 mit 17,5 mm Einschraublänge die Vergleichsrechnung mit geschnittenem Gewinde auf 2,5 % und liegt bei den Beispielen höchstens 2 % neben Blatt 1, beim Senkdeckel 8 % darunter. Scheiben unter Kopf und Mutter zählen mit ihrer eigenen Stauchung und dem Kontakt unter ihnen zu den freien Platten: Am Schraubenfeld mit Scheiben ISO 7089 wächst δ_P des Modells um ein Viertel, in der Vergleichsrechnung einer M12 mit Scheiben im Kontakt um 18 % und nach Blatt 1 um 4 %. Die eigene Rechnung kostet etwa so viel wie der Vorspannschritt; mit Volumenschrauben entfällt sie, die Schraube misst ihre Nachgiebigkeit dann gegen die Platten des Modells. Starr gekoppelt bleibt der Ring eben und bewegt sich als ein Stück mit dem Schraubenende; die Platten unter dem Kopf werden steifer, und mehr Biegemoment geht in die Schraube. Diese Wahl dient dem Vergleich mit Modellen, die starr koppeln. Die FE-Rechnung läuft nach **Verbindung prüfen und berechnen** im Hintergrund; das Fenster bleibt bedienbar, eine geänderte Eingabe beendet die laufende Rechnung, und der Nachweis erscheint, sobald die Schraubenkräfte vorliegen.

Über den Tabellen der FE-Rechnung steht, in Ergebnisansicht und Protokoll gleich, die Grundlage der gewählten Einstellungen: die Modellklasse des Schraubenmodells, seine bekannte Abweichung mit den Zahlen der Vergleichsrechnungen dieses Abschnitts, die Kopplung oder Auflage von Kopf und Mutter und was das Modell nicht abbildet. Die Hinweise darunter nennen die Einzelheiten.

| Ausgabe | Inhalt |
| --- | --- |
| Schraubenkräfte | je Schraube Vorspannkraft F_V, Schraubenkraft F_S unter Last, Schraubenzusatzkraft F_SA, Zusatzbiegemoment M_SA (größter Wert längs der Schraube) und M_Sb in der Mitte, Querkraft F_Q, Änderung der Plattenkraft F_PA, Restklemmkraft F_KR und Sicherheit gegen Gleiten S_G (R12) |
| Lastanteile der Axialkraft F_A | nur wenn beide Verfahren gelten, mindestens zwei Schrauben da sind und die Last eine Axialkraft hat: Die Starrkörpermechanik verteilt die Last linear über die Lage der Schrauben um ihren Schwerpunkt, als gleichmäßigen Anteil und als Anteile der Kippmomente, linear über x und über z (Blatt 2, Gl. (19)). Eine Ausgleichsrechnung legt dieselbe Ebene durch die FE-Kräfte; die Kippanteile stehen als Wert an der äußersten Schraube. Was die Ebene von den FE-Kräften übrig lässt, ist der Rest, den eine starre Platte nicht kennt, aus der Nachgiebigkeit der Platten und dem Kontakt der Trennfuge. Die Spalten heißen F_FE und F_starr; ΔF/F_starr ist die Differenz ΔF = F_FE − F_starr bezogen auf F_starr, in Prozent, bei einem Anteil unter einem Zehntel des größten starren Anteils ein Strich. So vergleicht die Tabelle große Werte mit großen, auch wo sich die Anteile an einer Schraube fast aufheben. |
| Vergleich mit der Starrkörpermechanik | nur wenn beide Verfahren für die Verbindung gelten: je Schraube drei Zeilen untereinander, mit den Spalten F_A, F_Q, F_SA und M_T; X steht für die Größe der Spalte: X_FE aus der FE-Rechnung, X_starr aus der Starrkörpermechanik und ΔX/|X_starr| in Prozent mit ΔX = X_FE − X_starr. Ist der starre Wert kleiner als ein Drittel der Summe der Beträge seiner Anteile, entsteht er als kleine Differenz großer Anteile; jede kleine Abweichung der Anteile würde dort zu einer großen Prozentzahl, und die Zeile ΔX/|X_starr| zeigt einen Strich. Die Kräfte selbst stehen in den Zeilen darüber. F_A aus FE ist F_SA + F_PA, also der Anteil der Last an der Schraube, der teils in die Schraube geht und teils die Trennfuge rings um sie entlastet. F_Q aus FE ist die Querkraft, die die Trennfuge rings um die Schraube durch Reibung überträgt, gesammelt wie F_PA. F_SA ist in der Zeile X_starr Φ_n · F_A, die Zusatzkraft im Nachweis nach Starrkörpermechanik. |
| Trennfugen | Klemmkraft und abgehobener Flächenanteil unter Vorspannkraft und unter Last, Summe der Schubkräfte, größte Pressung |
| Schraubentypen | Vorspannkraft, δ_S im Modell und nach Blatt 1, δ_P aus dem FE-Modell und nach Blatt 1, Krafteinleitungsfaktor n aus dem Modell und im Nachweis |
| Modellgröße | Knoten, Elemente, Unbekannte, Knotenpaare, die kleinste Zahl der Knotenpaare einer Trennfuge an einer Schraube, Kontaktrunden |

Die Beispiele mit den Voreinstellungen der FE-Rechnung zeigen, was die beiden Tabellen trennen. Beim „Schraubenfeld mit vier Schrauben M12“ stimmt der gleichmäßige Anteil überein, die Kippanteile sind im Modell 14 % größer, und ein Rest von 107 N bleibt. An der höchstbelasteten Schraube S2 sind das 11 % mehr Axialkraft. An S1 ergeben die Anteile 2000 N, −3200 N und 1125 N starr nur −75 N, aus FE −478 N; eine Prozentzahl wäre dort über 500 %, Δ zeigt deshalb einen Strich. Im Modell sammelt jede Schraube die Pressung der Trennfuge um sie herum, und deren Schwerpunkt liegt dort näher an der Feldmitte als die Schraubenachse; für dasselbe Moment werden die Kräfte größer. An der Schraubenreihe ist der Kippanteil im Modell 10 % kleiner (Rest 171 N), am Flansch mit acht Schrauben M6 unter einem Biegemoment 19 % kleiner: Dort trägt die Trennfuge außerhalb des Lochkreises Druck, der Hebel wird größer, und die beiden Schrauben auf der neutralen Achse tragen im Modell je rund 1,4 kN Zug, wo die starre Rechnung null ergibt. Die Starrkörpermechanik liegt also je nach Verbindung über oder unter dem Modell. Am Zylinderdeckel B5 mit 15 Schrauben unter Innendruck stimmt der gleichmäßige Anteil, doch F_A der einzelnen Schrauben streut um ihn. Die Streuung steckt ganz in F_PA, der Pressung der Trennfuge, die jede Schraube um sich sammelt: F_SA ist an allen Schrauben bis auf 1 % gleich. Mit 40 Knotenpaaren je Schraube streut F_A um bis zu 19 %; die grobe Stufe verfeinert deshalb auf 55 Paare (Abschnitt „FE-Kern“), und die feine Stufe mit 84 Paaren drückt die Streuung auf 4 %. F_SA hängt vor allem davon ab, wo die Last eintritt. Der Nachweis nimmt n aus der Eingabe, ohne Vorgabe n = 1 wie unter dem Kopf. Im Modell legen Halte- und Lastfläche den Weg der Last fest; das n, mit dem das Modell rechnet, steht als F_SA = n · Φ_K · F_A mit Φ_K nach Blatt 1 in der Tabelle der Schraubentypen, ausgeglichen über die Schrauben, an denen die Last zieht. Weichen beide n um mehr als ein Viertel voneinander ab, nennt ein Hinweis beide Werte. Mit den voreingestellten Flächen, der ganzen Unterseite gehalten und der ganzen Oberseite starr gekoppelt belastet, fließt die Last zum großen Teil an den Schrauben vorbei durch die Platten: Das Schraubenfeld rechnet im Modell mit n = 0,04, die Schraubenreihe mit 0,49, der Flansch mit 0,18, jeweils gegen n = 1 im Nachweis; F_SA liegt dort 50 bis 95 % unter Φ_n · F_A. Bei B1 und B5 kommt n im Nachweis aus Tabelle 2 für die Lasteinleitung der VDI-Beispiele (0,35 und 0,28), das Modell zieht dagegen an der ganzen Deckeloberseite und rechnet mit 0,50 und 0,62; F_SA liegt dort 46 und 123 % darüber. Bei B4 treffen sich beide mit 0,55 und 0,58. Der Vergleich von F_SA vergleicht also zwei Annahmen zur Krafteinleitung, nicht zwei Verfahren; erst mit derselben Lasteinleitung in Modell und Nachweis sagt er etwas über das Verfahren.

Hinweise unter der Überschrift nennen die verwendete Vorspannkraft, die Modellannahmen samt einer gehaltenen Fläche mit freiem Querschnitt, die Reibungszahl der Trennfuge, Netzstufe und Rechenzeit. Stellt sich der Gleitzustand nicht ein, gelten die Tabellen für eine haftende Trennfuge. Liegt dann an einer Schraube S_G bei 1 oder darunter, warnt das Programm und nennt die Schraube: Dort würde die Verbindung rutschen, und F_SA liegt höher als ausgewiesen. Das PDF-Protokoll enthält die FE-Rechnung als eigenes Kapitel mit denselben Tabellen und Hinweisen.

Das Modell entspricht der Modellklasse II nach Blatt 2, 7.2.2.4: Körper als Volumen, Schrauben als Balkenkette mit der Nachgiebigkeit nach Blatt 1, verteilend an die Auflageflächen gekoppelt, Kontakt in der Trennfuge, Vorspannung als erster Rechenschritt. Der Nachweis folgt Blatt 2, 7.4:

| Schritt | Mit den Ergebnissen der FE-Rechnung |
| --- | --- |
| R2 | Das Modell rechnet mit der kleinsten Vorspannkraft im Betrieb F_Vmin = F_Mzul/α_A − F_Z; die Trennfuge darf im Modell abheben. Geprüft wird der Anteil der Trennfuge, der unter Vorspannkraft geschlossen ist und unter Betriebslast offen; Flächen, die sich an anderer Stelle schließen, rechnet BoltJointCheck nicht dagegen: bis 2 % erfüllt, darüber „hebt teilweise ab“ und gelbes Urteil. Die 2 % decken die Ungenauigkeit des Netzes ab und stehen nicht in der Richtlinie. Bei den Beispielen, deren Trennfuge nach Blatt 1 geschlossen bleibt, öffnen sich je nach Netz bis zu 1,7 %; wo eine Trennfuge wirklich abhebt, sind es 5 % und mehr. Jede Stelle einer Trennfuge gehört zur Schraube mit der nächsten Achse; die Pressung dieser Stellen ergibt die Restklemmkraft F_KR je Schraube, bei mehreren Trennfugen die kleinste. Eine geforderte Klemmkraft F_KP ist erfüllt, wenn die kleinste Restklemmkraft F_KRmin eines Schraubentyps sie erreicht; das Protokoll nennt die Schraube dazu. Auch ohne geforderte Klemmkraft gilt eine Trennfuge als offen, wenn an einer Schraube höchstens 1 % der Vorspannkraft als Klemmkraft bleibt; R2 ist dann nicht erfüllt. Liegt eine vorgegebene Vorspannkraft über F_Vmin, zieht BoltJointCheck den Überschuss von den Klemmkräften ab. Die Klemmkraft gegen Gleiten F_KQ gibt das Modell je Schraube, siehe R12. |
| R3 | F_SA = F_S − F_V und M_SA = M_S − M_V sind die Schnittgrößen des Balkens, Gl. (90). Jede Prüfung nimmt die Schraube des Typs, die für sie am ungünstigsten ist: R8 die mit der größten Zugspannung F_SA/A_0 + M_SA/W_b im kleinsten Querschnitt, R9 die mit dem größten Ausschlag von F_SA/A_S + M_SA/W_S im Gewinde, R10 die mit der größten Kraft auf die Auflage. Gehört die größte Schraubenzusatzkraft zu einer anderen Schraube, nennt das Protokoll sie eigens. |
| R4 | F_Z nach Blatt 1 mit δ_P nach Blatt 1. |
| R5, R6 | Nach Blatt 1 mit den Werten des Modells: F_Mmin = F_Kerf + F_PA + F_Z, (R5/1), und F_Mmax = α_A·F_Mmin, (R6/1). Je Schraube gibt das Modell die Abnahme der Klemmkraft F_PA, auch durch exzentrische Lasten, und die Klemmkraft gegen Gleiten F_KQ wie in R12, aus Querlasten und Torsionsmomenten. Daraus folgt F_Kerf = max(F_KQ, F_KP + F_KA), (R2/4); ohne Querlast und Torsionsmoment ist F_KQ null, auch wo die Trennfuge örtlich schert, weil sich die Teile verformen. Die Klemmkraft gegen Abheben F_KA kommt aus der Modellrechnung nach Blatt 1, (R2/3). Wo diese die Verbindung nicht abdeckt, bleibt F_KA offen und das Protokoll sagt es. Maßgebend ist die Schraube mit dem größten F_Mmin; das Protokoll nennt sie. R7 vergleicht F_Mzul mit F_Mmax. |
| R7, R13 | F_Mzul und Anziehdrehmoment nach Blatt 1. |
| R8 | F_Smax = F_Mzul + F_SA mit dem Torsionsanteil nach Blatt 1; die Zugspannung erhält die Biegespannung M_SA/W_S aus dem Modell, Blatt 1, Gl. (149). Das Protokoll nennt M_SA/W_S als eigene Zeile. |
| R9 | σ_a = (σ_SAbo − σ_SAbu)/2 mit σ_SAb = F_SA/A_S + M_SA/W_S nach Gl. (93); bei einem Lastverhältnis von 0 ist der untere Zustand die Vorspannung allein. Bei jedem anderen Lastverhältnis belastet die FE-Rechnung die Verbindung nach dem Vorspannen in einem weiteren Lastschritt mit allen Lasten mal dem Lastverhältnis; F_SAu und M_SAu daraus geben σ_SAbu derselben Schraube, und die mittlere Schraubenkraft ist (F_SAo + F_SAu)/2. Der weitere Lastschritt verlängert die Rechnung etwa um die Dauer des Lastschritts. Ein Lastverhältnis unter 0 kehrt die Lasten um: Als Oberlast einer Schraube zählt dann der Zustand mit der größeren Spannung, die Beträge beider Biegemomente addieren sich in der Spannungsschwankung, und Klemmkräfte, Abheben und Gleiten nehmen den ungünstigeren Zustand. |
| R10, R11 | Nennpressung mit F_Smax, Gl. (92), und Einschraubtiefe nach Blatt 1. |
| R8, R9 zur Information | Dieselben Werte mit dem Spannungsdurchmesser d_S statt des Kerndurchmessers d_3 im freien Gewinde: Biegeanteil M_SA/W_S, σ_SAb und S_D. Die zweite Lösung behält den Kontaktzustand der Hauptrechnung (geschlossene Paare und Reibzustand je Schritt); die Balkenkette ändert nur ihre Balken, die Volumenschraube den Radius ihres freien Gewindes. Bei einem Lastverhältnis ungleich 0 kommt eine dritte Lösung unter der Unterlast mit dem Kontaktzustand des unteren Lastschritts hinzu, damit auch S_D mit d_S aus beiden Zuständen nach Gl. (93) folgt. Wollten mehr als 1 % der Knotenpaare unter den Lasten mit d_S ihren Zustand wechseln, nennen die Hinweise die Zahl. Am Flansch der Beispieldatei mit 8 × M6 kostet die zweite Lösung auf dem feinen Netz 10 % (Balkenkette) bzw. 12 % (Volumenschraube) der Rechenzeit; an der Schraube S-1 trifft sie mit der Volumenschraube die volle Rechnung mit d_S auf 0,3 % in F_SA und 0,7 % in M_SA. |
| R12 | Nach Blatt 1 mit den Werten des Modells, wie Blatt 2, 7.4, es zulässt. Eine Trennfuge gleitet als Ganzes: als Verschiebung in ihrer Ebene und Drehung um ihre Normale. Was sie antreibt, ist der Schub, den die Lasten zu jedem geschlossenen Knotenpaar hinzufügen; was sie hält, ist die Reibung. Maßgebend ist die starre Bewegung mit dem kleinsten Verhältnis von Reibungsleistung zu Leistung der Lasten, denn jede andere verspräche eine höhere Grenze (oberer Schrankensatz der Traglasttheorie). Eine Querkraft allein verschiebt, ein Drehmoment um eine Zentralschraube dreht um sie, ein Drehmoment auf ein Schraubenfeld dreht um dessen Mitte. Entlang dieser Bewegung bildet BoltJointCheck an jeder Schraube zwei Summen über ihre Knotenpaare: die Leistung des Schubs der Lasten und die Leistung der vollen Reibung μ_T · p. Querkraft und Torsion, die die Schraube daneben selbst trägt, zählen mit der Geschwindigkeit der Bewegung an ihrer Achse und mit der Drehrate. Das Verhältnis ist die Ausnutzung η; daraus folgen F_KQ = η · F_KR und S_G = F_KR/F_KQ = 1/η. Für eine Querkraft allein ist das F_KQ = F_Q/μ_T, für ein Drehmoment um eine Zentralschraube F_KQ = M_T/(μ_T · r) mit dem Reibradius r aus der Pressung des Modells, wie in Blatt 1 mit r_a. Bei mehreren Trennfugen zählt die mit der größten Ausnutzung. Hat sich die Trennfuge an einer Schraube ganz geöffnet, ist S_G dort null. Das Protokoll nennt die kleinste S_G der Schrauben eines Typs und bewertet sie wie im Einschraubennachweis: bis 1 nicht erfüllt, unter S_G,erf eine Warnung. Bei Querkräften ohne Torsionsmoment kommt die globale Sicherheit nach Gl. (94) mit der Restklemmkraft der Trennfuge aus dem Modell dazu. Am Beispiel B3 trägt die Trennfuge 105,4 N·m und die Schraube 4,5 N·m des Moments M_Y = 110 N·m; der Reibradius aus dem Modell beträgt 19,4 mm gegen r_a = 19,5 mm, und F_KQ = 56,6 kN und S_G = 1,31 stehen gegen 56,4 kN und 1,31 nach Blatt 1. Der Anteil gleitender Knotenpaare taugt dagegen nicht als Maß: Schon beim Anziehen dehnen sich die Teile quer zur Schraube unterschiedlich, und der Schub erreicht in fast allen Paaren μ · p, bei B3 in allen. Unter Last dreht sich der Schub dann in Lastrichtung, ohne dass die Verbindung rutscht. Am Beispiel `bolt-pattern` dreht die außermittige Querkraft die Platte; an der maßgebenden Schraube S3 ergibt das S_G = 1,32, die Starrkörpermechanik nennt dort 1,67 und an S2 1,48 gegen 1,50 aus dem Modell. Abscheren und Lochleibung wie im Einschraubennachweis der Modellrechnung, mit den Querkräften je Schraube aus der Starrkörpermechanik; lässt diese die Verbindung nicht verteilen (etwa bei unterschiedlichen Nenndurchmessern), gelten die Querkräfte des Modells, Trennfuge und Schraube zusammen. |

Grenzen: Den Kontakt unter Kopf und Mutter bildet nur die Volumenschraube ab, wahlweise. Eine Fase an der Bohrung d_ha hält Kopf, Mutter und Scheibe vom Ring zwischen Bohrung und d_ha fern, wie Blatt 1 sie für A_p und D_Km zählt: Der Plan beider Vernetzer bekommt einen Knotenring bei d_ha, an dem die Auflage beginnt. Ihr Werkstoff bleibt im Netz; in der Vergleichsrechnung freier Platten ändert er δ_P um 0,5 %. Die Last bleibt so vom freien Rand der Bohrung weg, der unter der Pressung am meisten nachgibt, und δ_P des Modells sinkt (Stützwirkung, Blatt 1, 5.5.4): bei einer M12 in der Bohrung 13,5 mit d_ha = 15 um 6 bis 7 %, in der Vergleichsrechnung um 4,5 %. Damit der Ring Platz hat, bekommt eine Bohrung mit Fase so viele Ecken, dass zur Bohrung und zum Rand der Auflage ein Streifen von einer Viertel Kantenlänge der Bohrung bleibt, höchstens 24. Eine schmalere Fase, etwa die von 0,35 mm in Beispiel B2, bekommt keinen Ring und wirkt im Modell nicht. Eine Scheibe unter Kopf oder Mutter ist ein eigener Ring aus Tetraedern mit d_1, d_2 und h_S: Sie liegt über Kontakt mit der Reibung μ_K auf dem Bauteil, Kopf oder Mutter drücken auf ihren Bereich bis d_W, und die Klemmlänge des Modells wächst um h_S. Die Stahlscheibe verteilt die Pressung zu ihrem Außendurchmesser hin (Blatt 1, Gl. (194)); Kopf und Mutter drücken sich dadurch weniger in die Bauteile ein, und δ_P des Modells sinkt, während Blatt 1 die Scheibe nur als Schicht im Verformungskegel zählt. Die Volumenschraube bildet einen Senkkopf als Kegel des Senkkegels ab, vom inneren Rand des Auflagerings bis zur Oberseite des Kopfs; die Ringe außerhalb des Schafts rücken radial auf den Kegel, die Klemmlänge beginnt beim Durchmesser d_W, und mit Kontakt in den Auflagen tragen die Paare im Kegel dessen Normale. Ein Senkkopf einer Balkenschraube liegt über Kontaktpaare mit der Normalen des Kegels und der Reibungszahl unter dem Kopf im Senkkegel, so dass er neben der axialen auch die radiale Keilkraft überträgt, beim Abgleiten (cos θ − μ_K sin θ)/(sin θ + μ_K cos θ) der axialen mit dem halben Senkwinkel θ, bei 90° und μ_K = 0,12 also 0,79. Die Wahl des Verfahrens wird nicht in der Projektdatei gespeichert.

## FE-Vergleichsrechnung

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

### Gleiches Netz in beiden Rechenprogrammen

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

### Dasselbe Volumenmodell in Code_Aster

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

## Normen

Die VDI-Richtlinien und die Normen (unter anderem DIN 13-1, DIN ISO 965-1, DIN EN ISO 898-1, DIN EN ISO 3506-1, DIN EN 10269, DIN EN ISO 4014, 4032, 4762, 7089, 8765, 10642 und DIN EN 20273) sind urheberrechtlich geschützt und nicht Teil des Repositorys. Nachlesen lassen sie sich zum Beispiel in technischen Bibliotheken.

## Lizenz

GPL-3.0-or-later, siehe `LICENSES/GPL-3.0-or-later.txt`.

Idee, Entscheidungen und Tests: Thorsten Schnebeck. Codingtool: Anthropic Claude Opus 5.6, Claude Opus 5.5 und Claude Fable 5.2 (KI-generierter Inhalt).
