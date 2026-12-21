# Application
app-title = Medienliste

# Media types
media-film = Film
media-series = Serie
media-book = Buch
media-comic = Comic
media-video-game = Videospiel
media-board-game = Gesellschaftsspiel

# Statuses
status-started = Angefangen
status-completed = Abgeschlossen
status-dropped = Abgebrochen
status-planned = Geplant

# Rating criteria
criterion-concept = Konzept
criterion-composition = Ausarbeitung
criterion-presentation = Darstellung
criterion-polish = Technik
criterion-personal = Persönlich

# Prompts and confirmations
prompt-title = Titel
prompt-release-year = Erscheinungsjahr
prompt-note = Notiz
prompt-parent-id = Gruppen-ID (optional)
prompt-media-type = Medientyp
prompt-status = Status
prompt-status-optional = Status (aktuell: { $current }, leer lassen zum Behalten)
confirm-delete = Eintrag „{ $title }“ wirklich löschen?
prompt-shortlist-size = Aktive Kurzlistengröße
prompt-rating-display = Bewertungsanzeigemodus
prompt-language = Sprache
prompt-data-file = Keine Datendatei gefunden. Wähle einen Ort
prompt-data-file-path = Pfad zur Datendatei
prompt-list-display-mode = Listenanzeigemodus
prompt-list-page-size = Listen-Seitengröße
prompt-episode-runtime = Folgenlaufzeit in Minuten
prompt-runtime = Filmdauer in Minuten
prompt-playtime = Spielzeit in Stunden
prompt-total = Gesamtanzahl Folgen oder Kapitel
prompt-progress-value = Fortschrittswert
prompt-progress-total = Fortschritt gesamt
prompt-rating-concept = Konzeptbewertung
prompt-rating-composition = Ausarbeitungsbewertung
prompt-rating-presentation = Darstellungsbewertung
prompt-rating-polish = Technikbewertung
prompt-rating-personal = Persönliche Bewertung
prompt-show-more = Mehr anzeigen? (j/n)
prompt-tag-action = Tags hinzufügen, entfernen oder ersetzen?
prompt-tag-names = Tag-Namen (durch Komma getrennt)
tag-action-add = Tags hinzufügen
tag-action-remove = Tags entfernen
tag-action-set = Tags ersetzen
tag-current-tags = Aktuelle Tags für Eintrag { $id }:
tag-no-tags = (keine Tags)
tag-added = Tags hinzugefügt
tag-removed = Tags entfernt
tag-set = Tags gesetzt

# Additional media fields
field-runtime-minutes = Laufzeit
field-value = Fortschrittswert
field-episodes-watched = Gesehene Folgen
field-total-episodes = Folgen insgesamt
field-episode-runtime-minutes = Folgenlaufzeit (Minuten)
field-chapters-read = Gelesene Kapitel
field-total-chapters = Kapitel insgesamt
field-hours-played = Stunden

# Field labels (for detail view)
field-type = Typ
field-status = Status
field-title = Titel
field-year = Jahr
field-completed-date = Abgeschlossen am
field-note = Notiz
field-parent = Gruppe
field-progress = Fortschritt
group-total-score = Gesamtbewertung
field-scores = Bewertungen
field-total = Gesamt
field-tags = Tags

# Table headers
table-id = ID
table-title = Titel
table-type = Typ
table-status = Status
table-info = Info
table-score = Bewertung

# Group progress
group-type = Gruppe
group-entries = Einträge

# Stats
stats-title = Statistik
stats-total-entries = Einträge gesamt: { $count }
stats-total-groups = Gruppen gesamt: { $count }
stats-by-type = Nach Typ:
stats-by-status = Nach Status:
stats-scores = Bewertungen:
stats-total = Gesamt
stats-activity = Aktivität:
stats-book-chapters = Buch: { $count } Kapitel
stats-comic-chapters = Comic: { $count } Kapitel
stats-film-hours = Film: { $hours } Stunden
stats-series-episodes = Serie: { $count } Episoden
stats-series-episodes-hours = Serie: { $count } Episoden | { $hours } Stunden
stats-videogame-hours = Videospiel: { $hours } Stunden
stats-boardgame-hours = Brettspiel: { $hours } Stunden
stats-top-tags = Top-Tags:

# Validation errors
validation-empty-title = Eintrag { $id } hat keinen Titel.
validation-duplicate-id = ID { $id } wird mehr als einmal verwendet.
validation-parent-not-found = Eintrag { $id } verweist auf fehlende Gruppe { $parent_id }.
validation-parent-is-media-item = Eintrag { $id } verweist auf Eintrag { $parent_id }, der keine Gruppe ist.
validation-media-type-mismatch = Eintrag { $id } hat Medientyp { $child_type }, aber Gruppe { $parent_id } hat Typ { $parent_type }.
validation-progress-exceeds-total = Eintrag { $id}: Fortschritt { $progress } übersteigt das Total von { $total }.
validation-completed-progress-mismatch = Eintrag { $id } ist abgeschlossen, aber sein Fortschritt ist { $progress } statt des Totals { $total }.
validation-media-specifics-mismatch = Die medienspezifischen Daten von Eintrag { $id } passen nicht zum Medientyp { $media_type }.
validation-unsupported-polish-rating = Eintrag { $id }: „Technik“ ist nur für Videospiele gültig.
validation-invalid-duration = Eintrag { $id } hat eine ungültige Laufzeit.
validation-invalid-hours = Eintrag { $id } hat eine ungültige Stundenzahl.
validation-invalid-total = Eintrag { $id } hat ein ungültiges Total von 0.
validation-invalid-rating = Eintrag { $id }: Bewertung für { $criterion } ist { $value }, erlaubter Bereich ist 0 bis 100.
validation-empty-tag = Eintrag { $id } hat einen leeren Tag.
validation-completed-date-mismatch = Eintrag { $id } muss genau dann ein Abschlussdatum haben, wenn der Status abgeschlossen ist.
validation-unsupported-schema-version = JSON-Schema-Version { $found } wird nicht unterstützt; Version { $expected } ist erforderlich.

# Storage errors
storage-io-error = Konnte „{ $path }“ nicht lesen: { $reason }
storage-invalid-json = Ungültiges JSON in Zeile { $line }, Spalte { $column}: { $message }
storage-validation-error = Die Liste enthält ungültige Einträge:
storage-serialization-error = Die Liste konnte nicht als JSON serialisiert werden: { $message }

# CLI messages
error-prefix = Fehler: { $message }
error-empty-input = Eingabe darf nicht leer sein.
error-invalid-input = Ungültige Eingabe.
error-invalid-rating = Ungültige Bewertung. Erlaubte Werte sind 0 bis 100.
error-invalid-status = Ungültiger Status.
error-not-a-media-item = Dieser Befehl funktioniert nur für Medieneinträge, nicht für Gruppen.
delete-declined = Löschen abgebrochen.
added-entry = Eintrag mit ID { $id } hinzugefügt.
added-group = Gruppe mit ID { $id } hinzugefügt.
entry-added-to-group = Eintrag { $id } zur Gruppe { $group_id } hinzugefügt.
entry-left-group = Eintrag { $id } hat seine Gruppe verlassen.
updated-entry = Eintrag { $id } aktualisiert.
status-overridden = „{ $title }“: Der angeforderte Status { $requested } wurde auf { $actual } geändert, weil der Fortschritt { $progress }/{ $total } beträgt.
rebuilt-entry = Eintrag mit ID { $id } neu aufgebaut.
updated-ratings = Bewertungen für Eintrag { $id } aktualisiert.
deleted-entry = Eintrag { $id } gelöscht.
increment-prompt = Eintrag zum Inkrementieren auswählen
no-recent-entries = Keine kürzlich aktiven Einträge gefunden.
increment-change = Der Fortschritt von „{ $title }“ wurde von { $before } auf { $after } erhöht.
increment-noop-zero = „{ $title }“ wurde nicht geändert, weil der Inkrementbetrag 0 ist.
increment-noop-at-max = „{ $title }“ ist bereits bei { $progress }; nichts geändert.
increment-noop-at-zero = „{ $title }“ ist bereits bei { $progress }; nichts geändert.
increment-noop-film-completed = „{ $title }“ ist bereits abgeschlossen; nichts geändert.
increment-noop-film-not-completed = „{ $title }“ ist nicht abgeschlossen; nichts geändert.
increment-noop = „{ $title }“ wurde nicht geändert.
increment-film-completed = „{ $title }“ wurde als abgeschlossen markiert.
increment-film-returned-planned = „{ $title }“ wurde zurück auf Geplant gesetzt.
increment-status-changed = Der Status von „{ $title }“ wurde von { $from } auf { $to } geändert.
increment-completed-date = „{ $title }“ wurde am { $date } abgeschlossen.
search-prompt = Eintrag zum Öffnen auswählen
search-no-matches = Keine Einträge gefunden.
error-noninteractive-selection = Mehrere Treffer gefunden; mit --first-match wird der erste ausgewählt.
config-updated = „{ $key }“ auf { $value } gesetzt.
config-reset = Konfiguration auf Standardwerte zurückgesetzt.
error-invalid-shortlist-size = active-shortlist-size muss größer als 0 sein.
error-invalid-language = Ungültige Sprache. Erlaubte Werte: en-US, de-DE.
error-invalid-rating-display = Ungültiger Bewertungsanzeigemodus. Erlaubte Werte: stars5, stars10, decimal10, halfstars, percent.
error-invalid-data-file = data-file muss ein nicht-leerer Pfad sein.
error-invalid-list-display-mode = list-display-mode muss einer der Werte sein: compact, flat, all.
error-invalid-list-page-size = list-page-size muss eine Zahl größer als 0 sein.
error-episode-runtime-series = --episode-runtime ist nur für Serien gültig.
error-runtime-film = --runtime ist nur für Filme gültig.
error-playtime-game = --playtime ist nur für Video- und Brettspiele gültig.
error-progress-type = --value/--total sind nur für Serien, Bücher und Comics gültig.
error-specific-field-mismatch = { $field } ist für { $media_type } nicht gültig.
error-progress-not-supported = Fortschritt ist für { $media_type } nicht gültig.
error-duplicate-group-id = Doppelte ursprüngliche Gruppen-ID { $id } im Import.
error-config-load = Konfiguration unter { $path } konnte nicht geladen werden: { $detail }
error-config-save = Konfiguration unter { $path } konnte nicht gespeichert werden: { $detail }
error-config-path = Konfigurationspfad konnte nicht aufgelöst werden: { $detail }
error-utility = { $detail }
field-episode-runtime = Episodenlaufzeit
field-runtime = Laufzeit
field-playtime = Spielzeit
error-storage-hint = Prüfe die konfigurierte Datendatei mit `medialist config get data-file` und ändere sie mit `medialist config set data-file <pfad>`.
warning-editor-unavailable = Editor nicht verfügbar; Notiz wurde nicht gespeichert.
error-missing-value = Ein Wert ist erforderlich. Interaktiven Modus verwenden oder über Kommandozeile angeben.
update-preview-header = Würde Eintrag { $id } aktualisieren:
update-confirm-prompt = Diese Änderungen übernehmen?
update-cancelled = Aktualisierung abgebrochen.

import-error-json = Ungültiges JSON
import-error-media-type = Ungültiger Medientyp
import-error-status = Ungültiger Status
import-error = Importfehler
import-imported = Importiert
import-progress = Importiere...
import-summary = Import abgeschlossen
import-some-failed = Einige Importe fehlgeschlagen

no-tags = Keine Tags.
error-tag-set-exclusive = --set kann nicht mit --add oder --remove kombiniert werden.

# Units
unit-minutes = Min
unit-hours = h
unit-unknown = ?
group-contains = enthält: { $count }

# Editor template
editor-note-for = Notiz für "{ $title }" ({ $type })
editor-status = Status
editor-write-below = --- Schreiben Sie Ihre Notiz unterhalb dieser Zeile ---
editor-lines-ignored = Zeilen, die mit # beginnen, werden ignoriert

# Localization helpers
exported-to = Exportiert nach { $path }
error-entry-not-found = Eintrag { $id } wurde nicht gefunden. Verwenden Sie medialist list, um verfügbare Einträge zu sehen.
error-not-a-group = Eintrag { $id } ist keine Gruppe.
error-unsupported-progress = Für Eintrag { $id } wird kein Fortschritt unterstützt.
error-no-progress = Eintrag { $id } hat keinen Fortschritt zum Inkrementieren.
error-no-eligible-entries = Keine Einträge entsprechen den Inkrement-Kriterien.
error-group-has-children = Gruppe { $id } kann nicht gelöscht werden, solange Einträge darauf verweisen.
error-same-media-type = Eintrag { $id } hat bereits den angeforderten Medientyp.
error-media-type-immutable = Der Medientyp kann nicht geändert werden; verwende rebuild.
error-group-not-empty = Gruppe { $id } kann nicht neu aufgebaut werden, solange sie Einträge enthält.
error-entry-has-parent = Eintrag { $id } hat bereits eine Gruppe.
error-group-media-type-mismatch = Der Medientyp von Eintrag { $id } stimmt nicht mit der Gruppe überein.
error-entry-not-in-group = Eintrag { $id } ist in keiner Gruppe.
error-rating-outside = Bewertung für { $criterion } liegt außerhalb des Bereichs für Anzeigemodus { $mode }.
error-confirmation = Löschbestätigung konnte nicht eingeholt werden: { $detail }
error-id-exhausted = Keine weiteren Eintrags-IDs verfügbar.
did-you-mean = Meinten Sie { $name }?

# Note templates
note-template-film =
    Konzept: Wie überzeugend sind die Ideen, Figuren, Themen und Konflikte des Films?
    Ausarbeitung: Wie überzeugend werden Handlung und Figuren entwickelt und miteinander verbunden? Wie gut funktionieren Pacing, innere Stimmigkeit und Payoffs?
    Darstellung: Wie wirkungsvoll machen Regie, Schauspiel, Bildgestaltung, Schnitt, Musik, Ton, Ausstattung und Atmosphäre die Inhalte erfahrbar?
    Persönlicher Eindruck: Wie stark spricht mich der Film persönlich an? Wie sehr berührt oder begeistert er mich, und wie gern würde ich ihn wiedersehen?

note-template-series =
    Konzept: Wie überzeugend sind die Ideen, Figuren, Themen und Konflikte der Serie?
    Ausarbeitung: Wie überzeugend entwickeln sich Handlung und Figuren über die Folgen hinweg? Wie gut funktionieren Pacing, Kontinuität und Payoffs?
    Darstellung: Wie wirkungsvoll machen Regie, Schauspiel, Bildgestaltung, Schnitt, Musik, Ton, Ausstattung und Atmosphäre die Inhalte erfahrbar?
    Persönlicher Eindruck: Wie stark spricht mich die Serie persönlich an? Wie sehr bin ich an sie gebunden, und wie gern möchte ich weiter- oder erneut schauen?

note-template-book =
    Konzept: Wie überzeugend sind die Ideen, Figuren, Themen und Konflikte des Buchs?
    Ausarbeitung: Wie überzeugend werden Handlung und Figuren entwickelt und miteinander verbunden? Wie gut funktionieren Aufbau, Pacing, innere Stimmigkeit und Payoffs?
    Darstellung: Wie wirkungsvoll vermitteln Sprache, Erzählstimme, Stil, Rhythmus, Dialoge und Anschaulichkeit die Inhalte?
    Persönlicher Eindruck: Wie stark spricht mich das Buch persönlich an? Wie sehr berührt oder beschäftigt es mich, und wie gern würde ich es wiederlesen?

note-template-comic =
    Konzept: Wie überzeugend sind die Ideen, Figuren, Themen und Konflikte des Comics?
    Ausarbeitung: Wie überzeugend werden Handlung und Figuren entwickelt und miteinander verbunden? Wie gut funktionieren Aufbau, Pacing, innere Stimmigkeit und Payoffs?
    Darstellung: Wie wirkungsvoll vermitteln Zeichenstil, Panelgestaltung, Seitenfluss, Lettering und Bildsprache die Inhalte?
    Persönlicher Eindruck: Wie stark spricht mich der Comic persönlich an? Wie sehr berührt oder begeistert er mich, und wie gern würde ich ihn wiederlesen?

note-template-video-game =
    Konzept: Wie überzeugend sind die Ideen, Figuren, Themen, Konflikte und Spielmechaniken des Spiels?
    Ausarbeitung: Wie überzeugend werden Handlung, Figuren und Spielverlauf entwickelt und miteinander verbunden? Wie gut funktionieren Progression, Abwechslung, Schwierigkeitskurve und Payoffs?
    Darstellung: Wie wirkungsvoll machen Grafikstil, Animationen, Musik, Sounddesign, Inszenierung und Atmosphäre die Inhalte erfahrbar?
    Technik: Wie zuverlässig und komfortabel lässt sich das Spiel nutzen? Wie gut sind Performance, Stabilität, Ladezeiten, Kamera, Steuerung, Speicherpunkte und Barrierefreiheit? Wie stark beeinträchtigen Bugs das Spielerlebnis?
    Persönlicher Eindruck: Wie stark spricht mich das Spiel persönlich an? Wie sehr packt es mich, und wie gern möchte ich weiterspielen oder es erneut erleben?

note-template-board-game =
    Konzept: Wie überzeugend sind die Ideen, Themen, Konflikte und Spielmechaniken des Spiels?
    Ausarbeitung: Wie überzeugend greifen Regeln und Mechaniken ineinander? Wie gut funktionieren Ablauf, Abwechslung, Balance und Spieldauer?
    Darstellung: Wie wirkungsvoll vermitteln Grafik, Symbole, Komponenten und Lesbarkeit die Inhalte und das Thema?
    Persönlicher Eindruck: Wie stark spricht mich das Spiel persönlich an? Wie viel Freude bereitet es mir, und wie gern würde ich es erneut spielen?
