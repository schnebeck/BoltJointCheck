# Validierung

*Zurück zur [README](../../README.md)*

Die Tests rechnen die Beispiele B1 bis B5 aus VDI 2230 Blatt 1:2015-11, Anhang B, nach. Eingabe sind die Projektdateien in `samples/`.

Für jedes dieser Beispiele steht jeder gedruckte Wert in einer Vergleichstabelle mit zwei Ergebnissen von BoltJointCheck: der durchgehenden Rechnung der Projektdatei und derselben Gleichung, gespeist mit den Zahlen, die die Richtlinie vor diesem Schritt druckt, mit ihren Rundungen und Tabellenwerten. Diese Gleichung trifft den gedruckten Wert auf eine Einheit der letzten gedruckten Stelle. Ausnahmen sind Werte aus den Tabellen A1 und A2 und einzelne Druckwerte in B3, B4 und B5, die aus ihren eigenen gedruckten Eingaben nicht folgen; sie treffen auf 2 %. Je Beispiel bespricht eine Seite jede Abweichung der durchgehenden Rechnung, und ein Test hält die Tabelle der Seite mit der Rechnung gleich.

| Beispiel | Seite | Größte Abweichungen der durchgehenden Rechnung | Gesamturteil |
| --- | --- | --- | --- |
| B1, Zentralschraube M12 × 60 – 10.9 eines Hydraulikkolbens, Axialkraft 24,9 kN, Restklemmkraft 1000 N | [b1.md](b1.md) | n −1,1 % (Tabelle 2 stetig interpoliert statt gerundet), M_A +0,85 % (Tabelle A1), alle übrigen unter 0,7 % | erfüllt, wie in der Richtlinie |
| B2, Scheibenkupplung, 12 × M16 – 10.9, Querkraft aus Drehmoment | [b2.md](b2.md) | alle unter 0,5 %; die Bohrungsfase d_ha = 17,7 mm begrenzt A_p und D_Km wie in der Richtlinie | erfüllt, wie in der Richtlinie |
| B3, Schwungrad an der Kurbelwelle, Hohlschraube M27 × 2 – 8.8 als Zentralschraube, Einschraubverbindung, Torsionsmoment M_Y = 110 N·m durch Reibung | [b3.md](b3.md) | m_ges +25 % (Abschätzung der Richtlinie mit π · d_min und 1,2 · P, BoltJointCheck mit π · D_1max und 2 · P), δ_P +2,4 % (Druckwert mit E = 2,1 · 10⁵ gerechnet), S_p +1,6 % (Druck gerundet), alle übrigen unter 0,6 % | erfüllt, wie in der Richtlinie |
| B4, Pleuelverschraubung, Taillenschraube M8 – 12.9 mit Zentrierbund, drehwinkelgesteuert über die Streckgrenze angezogen, Durchsteckschraubverbindung, exzentrisch verspannt und belastet | [b4.md](b4.md) | S_D +1,4 % und σ_SAbo −1,1 % (gedrucktes l_ers = 65,98 mm nicht nachrechenbar, Gleichung ergibt 67,04 mm), S_G +1,0 % und F_KR1min +0,7 % (F_MTab bei μ_Gmax aus Tabelle A2), alle übrigen unter 0,2 % | erfüllt, wie in der Richtlinie; S_G = 1,13 unter der empfohlenen 1,2, wie in der Richtlinie, die solche Verbindungen dem Konstrukteur zur Abwägung überlässt; die Beispieldatei setzt S_G,erf = 1,0 |
| B5, Zylinderdeckel, 15 × M20 × 60 – 10.9, Einschraubverbindung, exzentrisch verspannt und belastet | [b5.md](b5.md) | m_eff +9,6 % (Gl. (210) mit C_1 = 0,88 der schmalen Zylinderwand statt Ablesung in Bild 37), δ_M −1,5 % (Druckwert nicht nachrechenbar), alle übrigen unter 1 % | erfüllt, wie in der Richtlinie |

Der Test `crates/bjc-app/tests/vdi_verdicts.rs` verlangt für B1 bis B5 das Gesamturteil der Richtlinie.

VDI 2230 Blatt 2 enthält zum gebetteten Biegebalken kein Zahlenbeispiel; dessen Tests prüfen Gleichgewicht, Randbedingungen, den Grenzfall des starren Balkens und die Zählrichtung der Reihe.
