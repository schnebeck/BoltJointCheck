# Rechenzeit großer FE-Modelle

*English version: [performance.en.md](performance.en.md)*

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

## Leistungstest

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
