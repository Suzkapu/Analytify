# Analytify – offene Fragen

Stand 22. Dezember 2026 · Grundlage sind der [Gesamtplan](explanation/project-plan.md), die [Roadmap](../ROADMAP.md) und die bisherigen Designentscheidungen.

- **Erste Runde** · Fang mit den acht Fragen unter Start an. Die übrigen Abschnitte können wir einzeln besprechen, wenn das jeweilige Thema ansteht.
- **Antworten** · Die Kennung reicht, etwa „UI-03 wie vorgeschlagen“ oder „SYNC-02 nur im WLAN“. Ein Häkchen bedeutet, dass die Entscheidung oder das Prüfergebnis in der zuständigen Doku steht.
- **Prüfen** · Diese Punkte brauchen einen Test, eine Messung oder eine fachliche Klärung. Du musst dafür keine technische Lösung erraten.
- **Vorschläge** · Die Empfehlungen sind Gesprächsgrundlagen. Neue Werkzeuge und Änderungen am Stack brauchen jeweils eine eigene Entscheidung.

## 1. Start – was den ersten öffentlichen Release beeinflusst

- [ ] **START-01** Was machen wir, falls der öffentliche Spotify-Zugang mit eigener Client-ID zum Start ungeklärt bleibt? Ich würde den öffentlichen Spotify-Release zurückhalten und bis dahin alle Abläufe mit Beispieldaten testen. Soll es zusätzlich eine öffentliche Demo geben?
- [ ] **START-02** Müssen alle geplanten Plattformen am selben Tag öffentlich verfügbar sein? Alle Pakete und Prüfungen bleiben eingeplant. Die Frage ist, ob eine ausstehende Store-Freigabe die übrigen Veröffentlichungen aufhalten soll.
- [ ] **START-03** In welchen Ländern und für welche Altersgruppen soll die erste Version angeboten werden? Davon hängen Texte, Support und die rechtliche Prüfung ab.
- [ ] **START-04** Wer betreibt den öffentlichen Dienst, übernimmt Support und entscheidet über Releases und Notfälle? Rollen reichen hier. Private Kontaktdaten gehören nicht ins Repo.
- [ ] **START-05** Welcher monatliche Kostenrahmen gilt für Hosting, Datenbank, Backups, Builds und Verteilung? Welche einmaligen Kosten für Signierung und Testgeräte sind vertretbar?
- [ ] **START-06** Soll die Oberfläche ab 0.0.1 Deutsch und Englisch anbieten? Ich würde beide Sprachen von Beginn an im Layout testen, die Gerätesprache übernehmen und manuelles Umschalten ermöglichen.
- [ ] **START-07** Soll die erste öffentliche Version bestehende Nutzer schon zur Datenübernahme einladen oder erst nach der geprüften Migration? Mein Vorschlag ist ein separater Import ab der lokalen Datenbankphase.
- [ ] **START-08** Wer kann unabhängig PRs und Doku prüfen, wenn nur eine Person aktiv entwickelt? Wie soll ein dringender Fix behandelt werden, wenn diese Person nicht verfügbar ist? Die Agentenregel für main bleibt bestehen.

## 2. Oberfläche, Design und Bedienung

Orientierung geben [Design](explanation/design.md), [Screens](reference/screens.md) und [Interaktionsprüfungen](how-to/interaction-checks.md).

- [ ] **UI-01** Welche beiden oder drei Ansichten sollen wir zuerst visuell abstimmen? Ich würde Login, Stats mit und ohne Auswahl sowie eine volle Freundesliste nehmen. Damit sehen wir Glas, Textdichte und Gruppierung.
- [ ] **UI-02** Wie deutlich soll die Akzentfarbe in ruhenden Glasflächen sichtbar sein? Mein Vorschlag ist eine leichte Tönung der Kante, kräftige Farbe bei Fokus und aktiver Auswahl und eine neutrale Fläche hinter Text.
- [ ] **UI-03** Reichen Systemvorgabe, normales Glas und reduzierte Transparenz oder möchtest du die Stärke selbst einstellen? Ich würde zuerst auf einen stufenlosen Regler verzichten, damit alle Farbkombinationen überprüfbar bleiben.
- [ ] **UI-04** Sollen helle und dunkle Hintergründe zeitgesteuert oder mit dem System wechseln können? Welche Kombination aus Light, Ash, Dark und Onyx soll dafür pro Gerät gelten? Der erste Start bleibt Spotify + Dark.
- [ ] **UI-05** Sollen die Hintergrundpunkte unabhängig von der übrigen Bewegung abschaltbar sein? Soll die Startanimation ebenfalls einen eigenen Schalter bekommen?
- [ ] **UI-06** Darf der Startblitz bei sehr schnellem Laden ganz entfallen? Der aktuelle Entwurf öffnet die App sofort. Für die spätere Bewegung des A müssten wir entscheiden, ob sie auch bei einem schnellen Start sichtbar sein soll.
- [ ] **UI-07** Welche Schrift und welche Icons passen zur Wortmarke? Sollen wir mit Systemschriften anfangen oder eine einheitliche frei lizenzierte Schrift mitliefern? Vor der Wahl lange deutsche Texte und dreistellige Ränge vergleichen.
- [ ] **UI-08** Sollen große Spotify-Bilder ein kleines Symbol für den externen Link erhalten? Ich würde es zuerst bei großen Covern zeigen und bei kleinen Bildern nur den Fokusrahmen und einen zugänglichen Namen verwenden.
- [ ] **UI-09** Welche Bereiche brauchen getrennte Ansichten innerhalb eines Features? Soll beispielsweise die Playlist-Übersicht Kacheln behalten, während Songs darin immer als Liste erscheinen?
- [ ] **UI-10** Welche Aktionen soll der kurze Ansichtsbutton direkt anbieten? Ich würde Normal, Kompakt und Gerätestandard sofort zeigen und Breite sowie Spalten darunter anbieten.
- [ ] **UI-11** Wie weit soll die Anpassung der Navigation gehen? Dürfen alle mobilen Schnellzugriffe ersetzt werden? Darf man Desktop-Tabs ausblenden oder nur umsortieren? Jeder Bereich muss erreichbar bleiben.
- [ ] **UI-12** Soll auf großen Displays das Verhältnis zwischen Ranking und Details verschiebbar sein? Ich würde mit einem Drittel für die Liste starten und erst nach einem Nutzertest einen verschiebbaren Trenner ergänzen.
- [ ] **UI-13** Was soll beim Wechsel von einer mobilen Detailansicht zurück zur Liste passieren, wenn der ausgewählte Song durch einen Filter verschwunden ist? Vorschlag ist der nächste sichtbare Treffer, sonst das Suchfeld.
- [ ] **UI-14** Welche Darstellungswünsche sollen mit dem Konto wandern? Ich würde Layout, Zoom und Navigation je Gerät behalten und eine optionale Übernahme der Palette gesondert prüfen.
- [ ] **UI-15 · Prüfen** Welche Akzentrollen müssen für alle 20 Farbkombinationen angepasst werden? Text, inaktive Zustände, Diagramme und Fokus am tatsächlichen Glas über hellen und dunklen Bildstellen messen.
- [ ] **UI-16 · Prüfen** Wo brechen die Layouts bei vergrößerter Schrift, geteiltem Fenster, Querformat, Foldables oder Ultrawide um? Mit echter Tastatur und Screenreader prüfen, ob Fokus, Reihenfolge und Rückweg stimmen.

## 3. Spotify, Login und Konten

Siehe [Login und Gerätewechsel](reference/startup.md) sowie [Datenquellen](explanation/decisions/README.md#which-data-can-we-use).

- [ ] **LOGIN-01 · Prüfen** Welche öffentliche Zugangsform ist für Analytify tatsächlich zulässig? Welche Kontotypen, Endpunkte, Datenmengen und Berechtigungen stehen damit auf den Zielplattformen zur Verfügung?
- [ ] **LOGIN-02** Welche Domain, App-Kennung und welche Rückrufadressen sollen für Web, Desktop und Mobile reserviert werden? Entwicklungs-, Test- und Produktionszugänge getrennt halten.
- [ ] **LOGIN-03 · Prüfen** Können wir auf allen Plattformen die angezeigte Rückrufadresse unverändert kopieren und den Browserwechsel inklusive Abbruch, Neustart und falschem Konto zuverlässig testen?
- [ ] **LOGIN-04** Wie meldet man sich beim optionalen Analytify-Konto an und wie wird es wiederhergestellt, wenn Spotify vorübergehend ausfällt oder dauerhaft getrennt wird?
- [ ] **LOGIN-05** Darf ein Analytify-Konto mehrere Spotify-Konten verwalten? Falls ja, zu welchem Profil gehören Freunde, Freigaben, Geräte und Liga-Mitgliedschaften?
- [ ] **LOGIN-06** Wie viel darf ein neues Gerät nach erfolgreicher Kopplung übernehmen? Nur die Verbindungseinstellungen oder zusätzlich ausgewählte Einstellungen? Sync und Erfassung bleiben eigene Entscheidungen.
- [ ] **LOGIN-07 · Prüfen** Welche Kennung eignet sich für die manuelle Kopplung? Laufzeit, Fehlversuche, Sperren, erneute Bestätigung und Widerruf anhand von Missbrauchs- und Verwechslungstests festlegen.
- [ ] **LOGIN-08** Wie sollen wir auf gemeinsam genutzten Geräten mit Offline-Daten umgehen? Darf eine zuvor bestätigte Sitzung lokal weiterarbeiten oder braucht es eine erneute Gerätefreigabe?
- [ ] **LOGIN-09** Welche lokalen Daten bleiben nach Abmelden erhalten? Ich würde eine getrennte Aktion zum Entfernen der Kontodaten auf diesem Gerät anbieten und deren Umfang vorab anzeigen.
- [ ] **LOGIN-10** Wann wollen wir die unabhängige Quelle auswählen? Welche Mindestanforderungen gelten für Import, tägliche Rankings, reproduzierbare Ergebnisse und erlaubte Nutzung in der League? Der Anbieter bleibt bis zur Klärung offen.

## 4. Stats und Hörverlauf bis 0.1.0

- [ ] **STAT-01** Was zählt als Tagesstand, wenn mehrere Snapshots am selben Tag vorliegen? Ich würde den letzten vollständigen Stand als Standard anzeigen und die Uhrzeit sichtbar lassen.
- [ ] **STAT-02** Nach welcher Zeitzone gruppieren wir Plays auf Reisen? Soll sich ein alter Eintrag beim Wechsel der Gerätezeitzone auf einen anderen Tag verschieben können?
- [ ] **STAT-03** Was passiert, wenn der gewünschte Vergleichstag fehlt? Vorschlag ist, den nächstfrüheren verfügbaren Stand mit Datum anzubieten und die Auswahl bestätigen zu lassen.
- [ ] **STAT-04** Soll „letzter Stand“ immer den vorherigen gespeicherten Stand meinen oder den letzten Stand, den man selbst angesehen hat?
- [ ] **STAT-05** Wie weit soll die Suche in früheren Rankings zurückgehen? Welcher Treffer erscheint, wenn ein Song mehrmals aus den Top Songs fällt und zurückkehrt?
- [ ] **STAT-06** Passt die [Genre-Berechnung](reference/features.md#genres) mit einem gleich großen Anteil je Artist, aufgeteilt auf seine Genres? Alternative wäre eine Gewichtung nach Platzierung. Vollständige Ergebnisse sollen immer 100 % ergeben.
- [ ] **STAT-07** Sollen wir Genres ohne Zuordnung als „Unbekannt“ zeigen? Wie viele einzelne Genres bleiben sichtbar, bevor wir kleine Anteile unter „Weitere“ zusammenfassen?
- [ ] **STAT-08** Was macht einen besonders großen Aufstieg aus? Ab einer festen Zahl von Plätzen oder relativ zur Größe der Liste? Was passiert bei Gleichstand?
- [ ] **STAT-09** Welche Angaben gehören zusätzlich in die großen Songdetails? Beispielsweise Album, Anzahl erfasster Plays, beste Platzierung oder zuletzt gehört, jeweils mit Zeitraum und Quelle.
- [ ] **STAT-10** Welche Zeiträume sollen beim Hörverlauf direkt vergleichbar sein? Ich würde zuerst den gleich langen vorherigen Zeitraum anbieten und freie Datumsbereiche zulassen.
- [ ] **STAT-11 · Prüfen** Wie unterscheiden wir bei unvollständigen Zeitstempeln wiederholtes Hören von mehrfach übertragenen Ereignissen? Welche Unsicherheit müssen wir sichtbar machen?

## 5. Lokale Daten, Sync, Erfassung und Umzug

Grundlage sind [Backend](explanation/backend.md), [Schnittstellen](reference/api.md) und [Datenübernahme](how-to/backup-and-recovery.md).

- [ ] **SYNC-01** Welche Kategorien darf man für den ersten Upload einzeln wählen? Sollen Zeitgrenzen wie „nur ab heute“ zusätzlich zu Rankings und Plays möglich sein?
- [ ] **SYNC-02** Soll die App große Übertragungen auf WLAN beschränken können? Wann dürfen mobile Daten oder Hintergrundaktivität genutzt werden?
- [ ] **SYNC-03** Was soll beim ersten Abgleich passieren, wenn beide Geräte unterschiedliche Stände desselben Tages haben? Ich würde beide belegbaren Stände erhalten und nur echte Konflikte zur Entscheidung vorlegen.
- [ ] **SYNC-04** Wie viel lokalen Speicher darf Analytify verwenden? Welche Daten dürfen automatisch weichen, welche müssen vor dem Entfernen exportierbar sein?
- [ ] **SYNC-05** Wie lange soll ein Gerät offline bleiben können, bevor es beim Wiederverbinden einen vollständigen Abgleich braucht? Wie retten wir noch nicht übertragene Änderungen?
- [ ] **SYNC-06** Zu welcher Tageszeit läuft die tägliche Erfassung? Wie oft müssen wir den Hörverlauf nachladen, damit auch bei häufigem Hören möglichst keine Lücken entstehen?
- [ ] **SYNC-07** Wie lange bleiben automatisch erfasste Ergebnisse auf dem Server, wenn jemand Erfassung nutzt und Sync deaktiviert lässt? Was passiert nach Abholung oder Abschaltung?
- [x] **SYNC-08** Welche Daten aus dem alten Projekt sollen zusätzlich zu Stats und Hörverlauf übernommen werden? Kontozuordnungen, Playlists, Freigaben und Einstellungen einzeln entscheiden. **Entschieden:** nur die nötige Kontozuordnung, siehe [Import](reference/data-model.md#import-from-the-previous-app).
- [ ] **SYNC-09 · Prüfen** Welche Altbestände existieren ausschließlich im Browser oder auf früheren Geräten? Wie belegen wir Vollständigkeit, Eigentümer, Reihenfolge und den Erhalt mehrfacher Plays nach der Migration?
- [ ] **SYNC-10** Welches Exportformat brauchen Nutzer für einen unabhängigen lokalen Umzug? Soll ein Export auch wieder importiert werden können?
- [ ] **SYNC-11** Soll eine selbst gehostete Instanz später direkt in der App auswählbar sein? Wie sichtbar muss der aktuell verbundene Server beim Login und vor Uploads sein?

## 6. Playlists, Freunde, Freigaben und Vergleich

Die [Feature-Abläufe](reference/features.md) stehen bereits. Diese Fragen betreffen vor allem Ausnahmen und den Umgang mit Änderungen.

- [ ] **PLAY-01** Was darf man an eigenen Playlists direkt ändern? Ist die eigene Reihenfolge zunächst nur eine lokale Ansicht oder soll es eine ausdrückliche Aktion zum Schreiben nach Spotify geben?
- [ ] **PLAY-02** Wie behandeln wir lokale Dateien, nicht mehr verfügbare Titel, Podcasts und verschiedene Versionen desselben Songs bei Anzeige, Analyse und Kopie?
- [ ] **PLAY-03** Soll die manuelle Auswahl im Vergleich auch das Umsortieren vor dem Speichern erlauben? Ich würde die Reihenfolge der ersten Liste übernehmen und neue Titel der zweiten anhängen.
- [ ] **PLAY-04** Wie lange bleibt ein abgebrochener privater Entwurf erhalten? Darf man ihn nach einem Neustart weiterbearbeiten, wenn alle Zugriffsrechte noch gelten?
- [ ] **PLAY-05** Was passiert, wenn der Empfänger eine automatisch aktualisierte Playlist selbst bearbeitet? Vorschlag ist, vor dem Überschreiben anzuhalten und eine getrennte Kopie anzubieten.
- [ ] **SOC-01** Soll man Freunde ausschließlich über Einladung hinzufügen oder auch über einen öffentlichen Nutzernamen finden können? Für den Start würde ich bei QR und Link bleiben.
- [ ] **SOC-02** Wie lange gelten Einladungen und Anfragen? Sollen Sender abgelaufene Einladungen direkt erneuern können und welche Grenzen schützen vor wiederholten Anfragen?
- [ ] **SOC-03** Welche Informationen sieht ein Freund vor einer Freigabe? Darf das Spotify-Profil verlinkt werden, wenn der Analytify-Anzeigename davon abweicht?
- [ ] **SOC-04** Sollen Freigaben standardmäßig befristet sein? Bei geteilten Stats muss klar sein, ob nur einzelne Stände oder auch künftige Rankings sichtbar werden.
- [ ] **SOC-05** Wie soll das Entfernen eines Freundes vorhandene Freigaben behandeln? Ich würde die betroffenen Freigaben einzeln zeigen und gemeinsam widerrufbar machen. Beim Blockieren gilt bereits der sofortige Entzug.
- [ ] **SOC-06** Wie viele Personen dürfen in einen Vergleichsraum? Wann läuft er ab und wer darf ihn nach einem Verbindungsabbruch des Erstellers weiterführen?
- [ ] **SOC-07** Wie lange soll der Warteraum auf jemanden warten, der offline geht? Eine Änderung der Teilnehmer erfordert weiterhin neue Bestätigungen.
- [ ] **SOC-08** Wie gehen wir mit einer extern geänderten Playlist nach der Bestätigung um? Vorschlag ist, den bestätigten Stand festzuhalten und die neue Version erst nach erneuter Freigabe zu verwenden.

## 7. Song League

Die [Punkte aus tatsächlichen Rankings](reference/song-league.md) und der wöchentliche Wechsel am Freitag stehen fest.

- [ ] **LIGA-01** Was passiert bei einem fehlenden Startranking? Empfehlung ist, den Pick als ausstehend zu markieren, solange die Teilnahmebedingungen nicht verlässlich geprüft werden können.
- [ ] **LIGA-02** Was passiert mit aktiven Picks, wenn jemand austritt, entfernt wird oder den Zugriff auf seine Rankings entzieht? Ab wann endet die weitere Wertung?
- [ ] **LIGA-03** Steigen neue Mitglieder sofort in die laufende Wertung ein oder ab dem nächsten Freitag? Ich würde erst mit einem vollständigen Startstand werten.
- [ ] **LIGA-04** Dürfen zwei Personen denselben Song wählen? Darf ein bereits bestätigter Pick vor dem ersten Wertungstag korrigiert werden?
- [ ] **LIGA-05** Wie lange dürfen verspätete Tagesstände noch Punkte verändern? Wann gilt das Ergebnis als endgültig?
- [ ] **LIGA-06** Teilen sich Mitglieder mit gleich vielen Punkten einen Platz? Wie sollen wir einen Gleichstand auf Platz drei im Podium darstellen?
- [ ] **LIGA-07** Wer sieht die Aufschlüsselung nach Person, Song und Rang? Wie viel davon ist für die Nachvollziehbarkeit nötig und was könnte private Hörgewohnheiten verraten?
- [ ] **LIGA-08** Wie verhält sich die optionale Weekly-Picks-Playlist bei mehreren Ligen, abgelaufenen Berechtigungen oder einer unabhängigen Musikquelle?

## 8. Benachrichtigungen, Administration und Support

- [ ] **INFO-01** Welche Ereignisse sollen nach dem bewussten Aktivieren von Push vorausgewählt sein? Ich würde mit direkten Anfragen beginnen und Erinnerungen separat anbieten.
- [ ] **INFO-02** Brauchen wir Ruhezeiten, eine Zusammenfassung oder eine geräteübergreifende Unterdrückung von Meldungen, die bereits erledigt sind?
- [ ] **INFO-03** Wie viel darf auf dem Sperrbildschirm stehen? Vorschlag ist ein neutraler Text mit optionalen Details.
- [ ] **INFO-04 · Prüfen** Welche Zustellung ist bei geschlossener App pro Plattform zuverlässig und mit den FOSS-Zielen vereinbar? Wie funktioniert die App auf Android ohne Google-Dienste und auf Linux ohne Hintergrundprozess?
- [ ] **INFO-05** Welche Rollen dürfen moderieren, Jobs erneut starten, Einstellungen ändern oder Einsprüche bearbeiten? Welche Aktionen brauchen eine zweite Person?
- [ ] **INFO-06** Was passiert nach einer Meldung, wie erfährt man das Ergebnis und wann darf eine Entscheidung angefochten werden? Welche Informationen dürfen die Beteiligten voneinander sehen?
- [ ] **INFO-07** Über welchen privaten Kanal nehmen wir Sicherheitsmeldungen, Kontoprobleme und Löschanfragen an? Welche bereinigten Diagnosedaten kann man freiwillig mitsenden?

## 9. Architektur, Rust und Werkzeuge

Die [Workspace-Aufteilung](explanation/architecture.md) ist ein Vorschlag. Rust, Dioxus, die gemeinsame Oberfläche und die im [Stack](reference/tech-stack.md) genannten Plattformgrenzen bleiben die Grundlage.

- [ ] **DEV-01** Passt die Trennung in Client, Server, Core, UI, Plattform, Storage, Spotify und Features? Ich würde die Grenzen jetzt festhalten und einzelne Crates erst beim ersten echten Anwendungsfall anlegen.
- [ ] **DEV-02** Wie bilden wir künftige Musikquellen ab? Welche gemeinsamen Daten müssen vergleichbar sein, welche Funktionen bleiben strikt je Quelle getrennt?
- [ ] **DEV-03** Welche Versionen von Rust und Dioxus legen wir für den ersten reproduzierbaren Build fest? Wie oft aktualisieren wir die Toolchain und wie lange unterstützen wir ältere Entwicklungsumgebungen?
- [ ] **DEV-04 · Prüfen** Welche lokale Datenbank und welche Browser-Speicherung bestehen dieselben Tests für Transaktionen, Migrationen, Offline-Start und Wiederherstellung?
- [ ] **DEV-05 · Prüfen** Welche Rust-Bibliotheken für HTTP, Spotify-Autorisierung, sichere Ablage, QR, Diagramme und Zeitrechnung decken auch WebAssembly und Mobile ab? Pro Aufgabe erst die vorhandenen Möglichkeiten testen.
- [ ] **DEV-06 · Prüfen** Wie binden wir Supabase aus Rust an? Welche Operationen dürfen direkt laufen, welche gehen ausschließlich über den Server? Wo speichern wir fällige Jobs und deren Fortschritt?
- [ ] **DEV-07** Wo brauchen wir tatsächlich Live-Aktualisierungen? Ich würde den Warteraum zuerst untersuchen und für andere Ansichten Aktualisierung beim Öffnen gegen dauerhafte Verbindungen messen.
- [ ] **DEV-08** Wie definieren und versionieren wir API-Verträge, Fehlercodes und Migrationen so, dass ältere Clients neue optionale Felder vertragen? Wie lange müssen wir alte Formate lesen?
- [ ] **DEV-09** Welche Ausnahmen sind bei Plattformen zulässig, wenn eine native Funktion keine geeignete Rust-Anbindung hat? Vorschlag ist, die betroffene Integration vor einer Stackänderung separat zu besprechen.
- [ ] **DEV-10** Welche der [vorgeschlagenen Werkzeuge](how-to/dependency-review.md) nehmen wir nach Prüfung auf? cargo-mutants und cargo-deny zuerst bewerten, lychee und typos getrennt entscheiden.
- [ ] **DEV-11** Wie soll eine lokale Entwicklungsumgebung ohne echte Konten starten? Welche Beispieldaten brauchen wir für große Listen, fehlerhafte Antworten, abgelaufene Zugriffe und mehrere Geräte?

## 10. GitHub, Zusammenarbeit und Qualität

Siehe [Beitragsregeln](../CONTRIBUTING.md), [Tests](how-to/test.md), [Builds](how-to/build.md) und [manuelle Bedienung](how-to/github-actions.md).

- [ ] **GIT-01** Welche Felder sollen auf dem Projektboard verpflichtend sein? Ich würde mit Bereich, Auswirkung, Meilenstein, Iteration und Blockern anfangen. Brauchen wir zusätzlich Aufwandsschätzungen?
- [ ] **GIT-02** Wie lang soll eine Iteration sein und wie viele Aufgaben wollen wir gleichzeitig bearbeiten? Sollen wir nach Kalender oder nach einem vorführbaren Ergebnis planen?
- [ ] **GIT-03** Passt die Ausnahme beim Squash für die wiederkehrenden Release-PRs von development nach main? Mein Vorschlag bleibt Squash für Feature-PRs und ein Merge-Commit für die Veröffentlichung.
- [ ] **GIT-04** Soll es bei einem dringenden Produktionsfehler einen eigenen Hotfix-Zweig vom letzten veröffentlichten Stand geben, wenn development noch unfertige Änderungen enthält? Wie stellen wir die Rückübernahme sicher?
- [ ] **GIT-05 · Prüfen** Welche Regeln sind bereits aktiv, welche Checks müssen erst zuverlässig laufen und wie verhindern wir falsche Zielbranches, direkte Pushes und das Verschieben veröffentlichter Tags?
- [ ] **GIT-06** Wie groß dürfen gruppierte Dependency-PRs werden? Wöchentliche Gruppen nach Bereich sind vorgeschlagen. Wann teilen wir sie wegen Risiko, Laufzeit oder unklarem Fehler wieder auf?
- [ ] **GIT-07** Was gehört in die öffentlichen Release Notes und in welcher Sprache? Welche Informationen aus Issues und PRs dürfen automatisch übernommen werden und wer prüft die Zusammenfassung?
- [ ] **QA-01** Welche konkreten Geräte, Betriebssystemversionen und Browser können wir regelmäßig real testen? Welche müssen wir ausleihen oder über externe Testumgebungen abdecken?
- [ ] **QA-02 · Prüfen** Welche Werkzeuge eignen sich für Browser-, UI-, Screenreader- und visuelle Regressionstests? Können wir denselben Ablauf auf Web, Mobile und Desktop mit denselben Beispieldaten prüfen?
- [ ] **QA-03** Welche Abweichungen im visuellen Vergleich sind akzeptabel? Ich würde Animationen für reproduzierbare Bilder an definierten Zeitpunkten anhalten und Bewegung separat prüfen.
- [ ] **QA-04** Wie oft läuft der komplette Mutationstest zusätzlich zu den Release-Kandidaten? Wer dokumentiert gleichwertige Mutationen und entscheidet über ungeklärte Überlebende?
- [ ] **QA-05** Welche Zielwerte gelten für Kaltstart, Scrollen, Speicher, Akkuverbrauch und Antwortzeiten auf einem schwächeren Gerät? Erst mit repräsentativen Listen messen, dann Grenzwerte festlegen.
- [ ] **QA-06 · Prüfen** Wie viele parallele Jobs sind sinnvoll, bevor Runner, Speicher oder Datenbank ausbremsen? Mit warmem und kaltem Cache messen und zeigen, dass keine Pflichtfälle fehlen.
- [ ] **QA-07** Wie gehen wir mit sporadisch fehlschlagenden Tests um? Vorschlag ist, den ersten Fehler sichtbar zu halten und einen erfolgreichen zweiten Lauf allein nicht als Freigabe zu werten.

## 11. Betrieb, Backups, Testsystem und Veröffentlichung

Grundlage sind [Betrieb](how-to/server-operations.md), [Wiederherstellung](how-to/backup-and-recovery.md) und [Releaseplan](how-to/release.md).

- [ ] **OPS-01** Wo laufen Produktion, Staging und die getrennten Wiederherstellungstests? Welche Region, Serverarchitektur, Kapazität und getrennten Zugänge stehen zur Verfügung?
- [ ] **OPS-02** Wie viel Datenverlust in Minuten oder Stunden wäre maximal vertretbar? Wie lange darf eine Wiederherstellung dauern? Davon hängt ab, ob tägliche Backups neben den verpflichtenden Backups vor Änderungen ausreichen.
- [ ] **OPS-03** Wie lange sollen verifizierte Sicherungen aufbewahrt werden? Wer verwaltet die Schlüssel und wie funktioniert die Wiederherstellung bei Ausfall der zuständigen Person?
- [ ] **OPS-04** Wie aktuell muss die bereinigte Testkopie sein? Reichen ein automatischer Abgleich nach der Sicherung und ein manueller Knopf oder braucht es häufigere Aktualisierungen?
- [ ] **OPS-05 · Prüfen** Welche Produktionsdaten dürfen überhaupt als bereinigte Testdaten verwendet werden? Welche Fälle müssen wir künstlich nachbilden? Den gesperrten Rückweg und deaktivierte externe Aktionen nachweisen.
- [ ] **OPS-06** Welche eigenen Änderungen im Testsystem sollen ein erneutes Laden der Daten überleben? Ich würde persönliche Testfälle als getrennte, reproduzierbare Beispieldaten speichern.
- [ ] **OPS-07** Welche Grenzwerte für Fehlerquote, Antwortzeit und aufgestaute Sync-Aufträge stoppen den Wechsel zwischen den beiden Live-Versionen? Wann schalten wir automatisch zurück und wann muss jemand entscheiden?
- [ ] **OPS-08 · Prüfen** Reicht die Infrastruktur zum gleichzeitigen Betrieb beider Versionen? Wie lange brauchen offene Sitzungen und Hintergrundjobs zur Übergabe? Was passiert beim Ausfall des gesamten Servers?
- [ ] **OPS-09** Wer bekommt Warnungen bei fehlgeschlagenen Backups, Ausfällen oder verpasster Erfassung? Welche Meldungen sind sofort dringend und welche reichen in einer Zusammenfassung?
- [ ] **OPS-10** Welche Personen dürfen in GitHub einen Testdatenabzug, ein Deployment, ein Zurückschalten oder eine echte Datenwiederherstellung auslösen? Welche Bestätigung ist jeweils nötig?
- [ ] **OPS-11** Welche Vertriebskanäle wollen wir je Plattform nutzen? Wer verwaltet Signierung, Store-Konten und Schlüsselwechsel? Wie erhalten Nutzer außerhalb der Stores Updates?
- [ ] **OPS-12** Wie soll ein PWA-Update mit ungespeicherten Änderungen umgehen? Wann muss ein veralteter Client aktualisieren und wie bleiben lokale Daten und wartende Uploads dabei erhalten?
- [ ] **OPS-13** Brauchen wir einen separaten Vorabkanal für Testpakete? Wie verhindern wir Verwechslungen zwischen einer Testinstallation und der produktiven App auf demselben Gerät?

## 12. Datenschutz, Recht und FOSS

Hier geht es um offene Prüfaufträge für das [Datenschutzkonzept](reference/privacy.md) und die [Lizenzübersicht](reference/third-party-notices.md). Die Antworten hängen vom tatsächlichen Betrieb ab.

- [ ] **RECHT-01 · Prüfen** Sind Name, Logo, Wortmarke, Schriftarten und Grafiken in den geplanten Ländern und Vertriebswegen nutzbar? Welche Nachweise fehlen noch?
- [ ] **RECHT-02 · Prüfen** Welche Spotify-Nutzungen sind je Funktion zulässig, insbesondere Speicherung, Vergleich, Ableitungen, Hintergrundzugriff, Freigaben und League? Welche Funktionen bleiben bis zur Klärung deaktiviert?
- [ ] **RECHT-03 · Prüfen** Passt der vorgeschlagene Bestätigungsbutton zur endgültigen Vereinbarung? Wie dokumentieren wir Version und Zustimmung ohne erzwungenes Cloud-Konto?
- [ ] **RECHT-04 · Prüfen** Welche Daten verlassen bei Installation, erstem Start, Anmeldung und nach jeder einzelnen Freigabe tatsächlich das Gerät? Können wir das Ziel eines Starts ohne pauschalen Cookie-Banner für Web und Apps belegen?
- [ ] **RECHT-05 · Prüfen** Welche Zwecke, Rechtsgrundlagen, Empfänger, Regionen und Löschfristen gelten je Datenkategorie? Wie erreichen Löschungen Geräte, alte Sicherungen, Testkopien und bereits abgeschlossene Ligen?
- [ ] **RECHT-06** Wie sollen Nutzer ihre Daten einsehen, berichtigen, exportieren und löschen, wenn sie sich nicht mehr anmelden können? Wer bearbeitet solche Anfragen?
- [ ] **RECHT-07 · Prüfen** Welche Abhängigkeiten, proprietären Plattformdienste und Store-Bedingungen erfordern eine gesonderte Prüfung? Brauchen wir eine frei verteilbare Paketvariante ohne optionale proprietäre Dienste?
- [ ] **RECHT-08 · Prüfen** Wie liefern wir für jedes Paket und jede gehostete Version den passenden Quellstand, Bauanleitungen, Änderungen und Lizenzhinweise aus? Ist der Zugriff ohne Konto möglich?

## Was wir schon entschieden haben

- Login zuerst, danach Stats. Bis 0.1.0 gehören lokale Datenbank, Verlauf, optionaler Sync und getrennt aktivierbare automatische Erfassung dazu. Danach folgen Playlists, Freunde und die darauf aufbauenden Funktionen.
- Spotify + Dark als Startpunkt, fünf Paletten mit vier Hintergründen, zurückhaltendes Liquid Glass, skalierbare Grafik und eine gemeinsame anpassbare Oberfläche. Die Referenzgrößen sind Testfälle.
- Keine Song-Vorauswahl. Normal mit Kacheln und Kompakt als Liste, global und pro Feature einstellbar. Offene Aufgaben direkt am Feature. Die League wertet echte Rankings aus.
- Rust für eigene Logik, Tests und Automatisierung. Gemeinsame Komponenten, lokale Nutzung ohne verpflichtenden Cloud-Dienst und getrennte Freigaben.
- Feature-PRs nach development, Release-PRs nach main, Conventional Commits, Tests vor Veröffentlichung, parallele Unit-Tests bei jedem Push und vollständige Release-Prüfungen auch für Patches.
- Automatisierte Abläufe sollen in GitHub manuell auslösbar sein. Backups werden isoliert wiederhergestellt und geprüft. Testdaten fließen ausschließlich von der Produktionsseite in die Testumgebung.
