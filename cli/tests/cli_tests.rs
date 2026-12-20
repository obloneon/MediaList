use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

struct TestCli {
    dir: tempfile::TempDir,
}

impl TestCli {
    fn new() -> Self {
        Self {
            dir: tempdir().unwrap(),
        }
    }

    fn path(&self) -> &std::path::Path {
        self.dir.path()
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("medialist_cli").unwrap();
        cmd.current_dir(self.dir.path());
        // Isolate the global config dir so tests never read or write the real one.
        cmd.env("XDG_CONFIG_HOME", self.dir.path().join("xdg-config"));
        cmd
    }
}

#[test]
fn exit_codes_are_structured() {
    let cli = TestCli::new();
    cli.cmd()
        .args(["show", "999"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("not found"));
    cli.cmd()
        .args(["config", "set", "list-page-size", "0"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("greater than 0"));
}

#[test]
fn test_add_and_list() {
    let cli = TestCli::new();

    // Add a film
    cli.cmd()
        .args([
            "add",
            "--title",
            "Inception",
            "--media-type",
            "film",
            "--status",
            "completed",
            "--release-year",
            "2010",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("ID"));

    // List entries
    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Inception"))
        .stdout(predicate::str::contains("Film"))
        .stdout(
            predicate::str::contains("Completed").or(predicate::str::contains("Abgeschlossen")),
        );
}

#[test]
fn test_add_series_with_group() {
    let cli = TestCli::new();

    // Add group
    cli.cmd()
        .args([
            "new-group",
            "--title",
            "Breaking Bad",
            "--media-type",
            "series",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("ID"));

    // Add child (ID 1 for group)
    cli.cmd()
        .args([
            "add",
            "--title",
            "Season 1",
            "--media-type",
            "series",
            "--status",
            "completed",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    // List with groups
    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Breaking Bad"))
        .stdout(predicate::str::contains("Season 1"));
}

#[test]
fn test_delete_group_with_children_is_localized() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Group", "--media-type", "series"])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Child",
            "--media-type",
            "series",
            "--status",
            "planned",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["--lang", "de-DE", "delete", "1", "--skip-confirm"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Gruppe 1 kann nicht gelöscht werden",
        ));
}

#[test]
fn test_compact_group_shows_child_count_without_child_rows() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Dune Saga", "--media-type", "film"])
        .assert()
        .success();

    for (title, runtime) in [("Dune Part One", "458"), ("Dune Part Two", "120")] {
        cli.cmd()
            .args([
                "add",
                "--title",
                title,
                "--media-type",
                "film",
                "--status",
                "planned",
                "--runtime",
                runtime,
                "--parent-id",
                "1",
            ])
            .assert()
            .success();
    }

    cli.cmd()
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dune Saga"))
        .stdout(predicate::str::contains("contains: 2"))
        .stdout(predicate::str::contains("458min").not())
        .stdout(predicate::str::contains("Dune Part One").not());
}

#[test]
fn test_all_group_without_progress_has_empty_info() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Nolan", "--media-type", "film"])
        .assert()
        .success();

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Nolan"))
        .stdout(predicate::str::contains("contains:").not())
        .stdout(predicate::str::contains("0 (0)").not());
}

#[test]
fn test_increment_without_id_includes_grouped_entries() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Group", "--media-type", "series"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Child",
            "--media-type",
            "series",
            "--status",
            "started",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["increment", "--amount", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Child"));

    cli.cmd()
        .args(["show", "2"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1/?"))
        .stdout(predicate::str::contains("0/?").not());
}

#[test]
fn test_film_increment_feedback_distinguishes_no_change() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Film",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["increment", "--id", "1", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Film was marked as completed"))
        .stderr(predicate::str::contains("Film was completed on"));

    cli.cmd()
        .args(["increment", "--id", "1", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "already completed; nothing changed",
        ))
        .stderr(predicate::str::contains("status changed").not())
        .stderr(predicate::str::contains("completed on").not());

    cli.cmd()
        .args(["increment", "--id", "1", "--amount=-1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("was moved back to planned"));
}

#[test]
fn test_series_increment_reports_change_status_and_noop() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Series",
            "--media-type",
            "series",
            "--status",
            "started",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "1", "--progress-total", "3"])
        .assert()
        .success();

    cli.cmd()
        .args(["increment", "--id", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Progress for Series increased from 0/3 to 1/3",
        ));

    cli.cmd()
        .args(["increment", "--id", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Progress for Series increased from 1/3 to 2/3",
        ));

    cli.cmd()
        .args(["increment", "--id", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Progress for Series increased from 2/3 to 3/3",
        ))
        .stdout(predicate::str::contains(
            "Status for Series changed from Started to Completed",
        ));

    cli.cmd()
        .args(["increment", "--id", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("already at 3/3; nothing changed"));
}

#[test]
fn test_parent_id_zero_omits_and_clears_parent() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Standalone",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--parent-id",
            "0",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["new-group", "--title", "Group", "--media-type", "series"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Child",
            "--media-type",
            "series",
            "--status",
            "planned",
            "--parent-id",
            "2",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "3", "--parent-id", "0", "--skip-confirm"])
        .assert()
        .success();

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Standalone"))
        .stdout(predicate::str::contains("Child"));
}

#[test]
fn test_update_reopens_completed_series_when_progress_drops() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Series",
            "--media-type",
            "series",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args([
            "update",
            "1",
            "--status",
            "completed",
            "--progress",
            "5",
            "--progress-total",
            "5",
            "--skip-confirm",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "1", "--progress", "4", "--skip-confirm"])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("4/5"))
        .stdout(predicate::str::contains("Started"));
}

#[test]
fn test_update_clear_note_and_release_year() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Clearable",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--release-year",
            "2001",
            "--note",
            "remove me",
        ])
        .assert()
        .success();

    cli.cmd()
        .args([
            "update",
            "1",
            "--clear",
            "note",
            "--clear",
            "release-year",
            "--skip-confirm",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("remove me").not())
        .stdout(predicate::str::contains("2001").not());
}

#[test]
fn test_rebuild_changes_type_and_rejects_nonempty_group() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Movie",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--runtime",
            "90",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["rebuild", "1", "--media-type", "book"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ID 2"));

    cli.cmd()
        .args(["show", "2"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Book"))
        .stdout(predicate::str::contains("0/?"));

    cli.cmd()
        .args(["new-group", "--title", "Group", "--media-type", "series"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Child",
            "--media-type",
            "series",
            "--status",
            "planned",
            "--parent-id",
            "3",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["rebuild", "3", "--media-type", "film"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be rebuilt"));
}

#[test]
fn test_empty_group_has_no_bogus_score() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Empty", "--media-type", "film"])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1/5").not());
}

#[test]
fn test_rating_workflow() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Test Movie",
            "--media-type",
            "film",
            "--status",
            "completed",
        ])
        .assert()
        .success();

    // Rate it (ID 1)
    cli.cmd()
        .args([
            "rate",
            "1",
            "--concept",
            "5",
            "--composition",
            "4",
            "--presentation",
            "5",
            "--personal",
            "5",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("aktualisiert").or(predicate::str::contains("updated")));

    // Show details
    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Concept").or(predicate::str::contains("Konzept")));
}

#[test]
fn test_progress_tracking() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Book 1",
            "--media-type",
            "book",
            "--status",
            "started",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "1", "--progress", "5", "--progress-total", "20"])
        .assert()
        .success()
        .stdout(predicate::str::contains("aktualisiert").or(predicate::str::contains("updated")));

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("5").or(predicate::str::contains("20")));
}

#[test]
fn test_language_switching() {
    let cli = TestCli::new();

    // Add in English (default)
    cli.cmd()
        .args([
            "add",
            "--title",
            "Test",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    // List in English
    cli.cmd()
        .args(["--lang", "en-US", "list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Planned")); // English status

    // List in German
    cli.cmd()
        .args(["--lang", "de-DE", "list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Geplant")); // German status
}

#[test]
fn test_filter_and_search() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Film A",
            "--media-type",
            "film",
            "--status",
            "completed",
        ])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Series B",
            "--media-type",
            "series",
            "--status",
            "started",
        ])
        .assert()
        .success();

    // Filter by type
    cli.cmd()
        .args(["list", "--list-display-mode", "all", "--media-type", "film"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Film A"))
        .stdout(predicate::str::contains("Series B").not());

    // Search
    cli.cmd()
        .args(["list", "--list-display-mode", "all", "--search", "Series"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Series B"))
        .stdout(predicate::str::contains("Film A").not());
}

#[test]
fn test_delete_confirmed_with_skip_confirm_flag() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "To Delete",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    // --skip-confirm skips the interactive confirmation prompt.
    cli.cmd()
        .args(["delete", "1", "--skip-confirm"])
        .assert()
        .success()
        .stdout(predicate::str::contains("deleted").or(predicate::str::contains("gelöscht")));

    // Entry gone
    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("To Delete").not());
}

#[test]
fn test_delete_without_skip_confirm_requires_confirmation() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "To Keep",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    // Without --skip-confirm there is no terminal in the test harness, so the
    // interactive confirmation cannot complete and the entry survives.
    let output = cli
        .cmd()
        .args(["delete", "1"])
        .output()
        .expect("failed to spawn media_list");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        stderr.contains("confirmation") || stderr.contains("terminal"),
        "unexpected stderr: {stderr}"
    );

    // Entry still present
    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("To Keep"));
}

#[test]
fn test_group_delete_protection() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Series", "--media-type", "series"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Season 1",
            "--media-type",
            "series",
            "--status",
            "started",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    // Try to delete group with children
    cli.cmd()
        .args(["delete", "1"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("refer to it").or(predicate::str::contains("verweisen")));
}

#[test]
fn test_search_command_single_match() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Alpha Film",
            "--media-type",
            "film",
            "--status",
            "completed",
        ])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Unrelated",
            "--media-type",
            "book",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["search", "Alpha Film"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Alpha Film"))
        .stdout(predicate::str::contains("Unrelated").not());
}

#[test]
fn test_search_command_finds_groups() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["new-group", "--title", "Dune Saga", "--media-type", "film"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Dune Part One",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--runtime",
            "120",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["search", "Dune Saga"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dune Saga"))
        .stdout(predicate::str::contains("Dune Part One"));
}

#[test]
fn test_search_command_no_matches() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Only Entry",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["search", "DefinitelyNotThere"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("No entries matched the search.")
                .or(predicate::str::contains("Keine Einträge gefunden.")),
        );
}

#[test]
fn test_config_command() {
    let cli = TestCli::new();

    // `config` writes to an isolated config dir (see `TestCli`).
    cli.cmd()
        .args(["config", "get", "active-shortlist-size"])
        .assert()
        .success()
        .stdout(predicate::str::contains("8"));

    cli.cmd()
        .args(["config", "set", "rating-display", "percent"])
        .assert()
        .success();

    cli.cmd()
        .args(["config", "get", "rating-display"])
        .assert()
        .success()
        .stdout(predicate::str::contains("percent"));
}

#[test]
fn test_import_accepts_hyphenated_media_types() {
    let cli = TestCli::new();
    let import_path = cli.path().join("imports.jsonl");
    std::fs::write(
        &import_path,
        "{\"title\":\"Game\",\"media_type\":\"video-game\",\"status\":\"planned\"}\n\
         {\"title\":\"Board\",\"media_type\":\"board-game\",\"status\":\"planned\"}\n",
    )
    .unwrap();

    cli.cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Game"))
        .stdout(predicate::str::contains("Board"));
}

#[test]
fn test_episode_runtime_series_only() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Show",
            "--media-type",
            "series",
            "--status",
            "planned",
            "--episode-runtime",
            "45",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("45"));

    cli.cmd()
        .args([
            "add",
            "--title",
            "Film",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--episode-runtime",
            "90",
        ])
        .assert()
        .failure();

    cli.cmd()
        .args([
            "update",
            "1",
            "--status",
            "planned",
            "--episode-runtime",
            "60",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("60"));
}

#[test]
fn test_update_runtime_playtime_and_progress() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Film",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--runtime",
            "90",
        ])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Game",
            "--media-type",
            "video-game",
            "--status",
            "started",
            "--playtime",
            "2.5",
        ])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Show",
            "--media-type",
            "series",
            "--status",
            "started",
            "--episode-runtime",
            "45",
        ])
        .assert()
        .success();

    // Non-interactive single-field updates must not prompt.
    cli.cmd()
        .args(["update", "1", "--runtime", "120"])
        .assert()
        .success();
    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("120"));

    cli.cmd()
        .args(["update", "2", "--playtime", "3.5"])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "3", "--progress", "5", "--progress-total", "8"])
        .assert()
        .success();
    cli.cmd()
        .args(["show", "3"])
        .assert()
        .success()
        .stdout(predicate::str::contains("5/8"));

    // Increment completes a film and adds one hour to a game.
    cli.cmd()
        .args(["increment", "--id", "1"])
        .assert()
        .success();
    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Completed"));

    cli.cmd()
        .args(["increment", "--id", "2"])
        .assert()
        .success();
    cli.cmd()
        .args(["show", "2"])
        .assert()
        .success()
        .stdout(predicate::str::contains("4.5"));
}

#[test]
fn test_stats_uses_localized_labels() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Buch",
            "--media-type",
            "book",
            "--status",
            "started",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["update", "1", "--progress", "1", "--progress-total", "2"])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Film",
            "--media-type",
            "film",
            "--status",
            "completed",
            "--runtime",
            "90",
        ])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Spiel",
            "--media-type",
            "video-game",
            "--status",
            "started",
            "--playtime",
            "2.0",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["--lang", "de-DE", "stats"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Buch:"))
        .stdout(predicate::str::contains("Film:"))
        .stdout(predicate::str::contains("Videospiel:"))
        .stdout(predicate::str::contains("Book:").not());
}

#[test]
fn test_stats_film_hours_only_count_when_completed() {
    let cli = TestCli::new();

    // Planned film should not contribute film hours.
    cli.cmd()
        .args([
            "add",
            "--title",
            "Planned Film",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--runtime",
            "120",
        ])
        .assert()
        .success();

    // Completed film should contribute film hours.
    cli.cmd()
        .args([
            "add",
            "--title",
            "Completed Film",
            "--media-type",
            "film",
            "--status",
            "completed",
            "--runtime",
            "90",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["stats"])
        .assert()
        .success()
        // Completed film runtime counts (90 min = 1.5 hours).
        .stdout(predicate::str::contains("1.5 hours"))
        // Planned film does not add to the total (would be 3.5 hours if it did).
        .stdout(predicate::str::contains("3.5 hours").not());
}

#[test]
fn test_media_type_order_is_locale_aware_and_groups_games() {
    let cli = TestCli::new();

    for (title, media_type) in [
        ("TSeries", "series"),
        ("TFilm", "film"),
        ("TBook", "book"),
        ("TComic", "comic"),
        ("TVideo", "video-game"),
        ("TBoard", "board-game"),
    ] {
        cli.cmd()
            .args([
                "add",
                "--title",
                title,
                "--media-type",
                media_type,
                "--status",
                "planned",
            ])
            .assert()
            .success();
    }

    let stats = cli
        .cmd()
        .args(["--lang", "de-DE", "stats"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stats = String::from_utf8(stats).unwrap();
    let pos = |needle: &str| stats.find(needle).unwrap();
    assert!(pos("Buch") < pos("Comic"));
    assert!(pos("Comic") < pos("Film"));
    assert!(pos("Film") < pos("Gesellschaftsspiel"));
    assert!(pos("Gesellschaftsspiel") < pos("Videospiel"));
    assert!(pos("Videospiel") < pos("Serie"));

    let list = cli
        .cmd()
        .args([
            "list",
            "--sort",
            "media-type",
            "--list-display-mode",
            "all",
            "--format",
            "json",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let list = String::from_utf8(list).unwrap();
    let pos = |needle: &str| list.find(needle).unwrap();
    assert!(pos("TBook") < pos("TComic"));
    assert!(pos("TComic") < pos("TFilm"));
    assert!(pos("TFilm") < pos("TVideo"));
    assert!(pos("TVideo") < pos("TBoard"));
    assert!(pos("TBoard") < pos("TSeries"));
}

#[test]
fn test_config_data_file_path() {
    let cli = TestCli::new();
    let data_path = cli.path().join("custom.json");

    cli.cmd()
        .args(["config", "set", "data-file", data_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["config", "get", "data-file"])
        .assert()
        .success()
        .stdout(predicate::str::contains(data_path.to_str().unwrap()));

    // Entries are written to the configured file, not the CWD default.
    cli.cmd()
        .args([
            "add",
            "--title",
            "Configured",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    assert!(data_path.exists());
    assert!(!cli.path().join("media_list.json").exists());
}

#[test]
fn test_config_data_file_directory_appends_default() {
    let cli = TestCli::new();
    let sub = cli.path().join("sub");
    std::fs::create_dir(&sub).unwrap();

    cli.cmd()
        .args(["config", "set", "data-file", sub.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args([
            "add",
            "--title",
            "InDir",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    assert!(sub.join("media_list.json").exists());
}

#[test]
fn test_config_set_empty_data_file_fails() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["config", "set", "data-file", ""])
        .assert()
        .failure();
}

#[test]
fn test_storage_io_error_shows_config_hint() {
    let cli = TestCli::new();
    let bad_path = cli.path().join("missing-dir").join("list.json");

    cli.cmd()
        .args(["config", "set", "data-file", bad_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["list"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("config set data-file"));
}

#[test]
fn test_config_reset_restores_defaults() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["config", "set", "list-page-size", "50"])
        .assert()
        .success();

    cli.cmd().args(["config", "reset"]).assert().success();

    cli.cmd()
        .args(["config", "get", "list-page-size"])
        .assert()
        .success()
        .stdout(predicate::str::contains("20"));

    cli.cmd()
        .args(["config", "get", "list-display-mode"])
        .assert()
        .success()
        .stdout(predicate::str::contains("compact"));
}

#[test]
fn test_config_set_invalid_shortlist_size() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["config", "set", "active-shortlist-size", "0"])
        .assert()
        .failure();
}

#[test]
fn test_export_csv_contains_entries() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Export Me",
            "--media-type",
            "film",
            "--status",
            "completed",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["export", "--format", "csv"])
        .assert()
        .success()
        .stdout(predicate::str::contains("id,title,media_type,status,score"))
        .stdout(predicate::str::contains("Export Me"));
}

#[test]
fn test_export_markdown_puts_note_in_subheading() {
    let cli = TestCli::new();
    let output = cli.path().join("list.md");

    cli.cmd()
        .args([
            "add",
            "--title",
            "Noted",
            "--media-type",
            "film",
            "--status",
            "planned",
            "--note",
            "line with | pipe",
        ])
        .assert()
        .success();
    cli.cmd()
        .args([
            "export",
            "--format",
            "markdown",
            "-o",
            output.to_str().unwrap(),
        ])
        .assert()
        .success();

    let markdown = std::fs::read_to_string(output).unwrap();
    assert!(markdown.contains("### Note"));
    assert!(markdown.contains("line with | pipe"));
    assert!(!markdown.contains("| Note |"));
}

#[test]
fn test_export_csv_escapes_quotes_and_commas() {
    let cli = TestCli::new();
    let output = cli.path().join("list.csv");

    cli.cmd()
        .args([
            "add",
            "--title",
            "A, \"quoted\" title",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["export", "--format", "csv", "-o", output.to_str().unwrap()])
        .assert()
        .success();

    let csv = std::fs::read_to_string(output).unwrap();
    assert!(csv.contains("\"A, \"\"quoted\"\" title\""));
}

#[test]
fn test_import_accepts_exported_game_and_tags_fields() {
    let cli = TestCli::new();
    let import_path = cli.path().join("games.jsonl");
    std::fs::write(
        &import_path,
        "{\"title\":\"Game\",\"media_type\":\"video_game\",\"status\":\"planned\",\"tags\":[\"fun\"]}\n",
    )
    .unwrap();

    cli.cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Video game"))
        .stdout(predicate::str::contains("fun"));
}

#[test]
fn test_import_jsonl_groups_and_children() {
    let cli = TestCli::new();
    let import_path = cli.path().join("groups.jsonl");
    std::fs::write(
        &import_path,
        "{\"kind\":\"group\",\"id\":10,\"title\":\"Saga\",\"media_type\":\"film\"}\n{\"kind\":\"item\",\"id\":11,\"title\":\"Film\",\"media_type\":\"film\",\"status\":\"planned\",\"parent_id\":10}\n",
    )
    .unwrap();

    cli.cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Saga"))
        .stdout(predicate::str::contains("Film"));
}

#[test]
fn test_import_restores_specifics_and_scores() {
    let cli = TestCli::new();
    let import_path = cli.path().join("game.jsonl");
    std::fs::write(
        &import_path,
        "{\"title\":\"Game\",\"media_type\":\"video-game\",\"status\":\"started\",\"specifics\":{\"kind\":\"video_game\",\"hours\":2.5},\"scores\":{\"concept\":80}}\n",
    )
    .unwrap();

    cli.cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2.5 h"))
        .stdout(predicate::str::contains("4/5"));
}

#[test]
fn test_import_reports_errors_and_imports_valid_lines() {
    let cli = TestCli::new();
    let import_path = cli.path().join("imports.jsonl");
    std::fs::write(
        &import_path,
        "{\"title\":\"Imported\",\"media_type\":\"film\",\"status\":\"planned\"}\n\
         {\"title\":\"Bad\",\"media_type\":\"nope\",\"status\":\"planned\"}\n",
    )
    .unwrap();

    cli.cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .failure()
        .stderr(predicate::str::contains("line 2"));

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Imported"));
}

#[test]
fn test_add_without_note_does_not_store_template() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "NoNote",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("NoNote"))
        .stdout(predicate::str::contains("Concept:").not());
}

#[test]
fn test_rating_display_override_is_used_for_show_and_list() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Rated",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["--rating-mode", "percent", "rate", "1", "--concept", "50"])
        .assert()
        .success();

    cli.cmd()
        .args(["--rating-mode", "percent", "show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("50%"))
        .stdout(predicate::str::contains("3/5").not());
    cli.cmd()
        .args([
            "--rating-mode",
            "percent",
            "list",
            "--list-display-mode",
            "all",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("50%"))
        .stdout(predicate::str::contains("3/5").not());
}

#[test]
fn test_explicit_status_override_is_reported() {
    let cli = TestCli::new();

    cli.cmd()
        .args([
            "add",
            "--title",
            "Conflict",
            "--media-type",
            "series",
            "--status",
            "started",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["update", "1", "--progress-total", "10"])
        .assert()
        .success();

    cli.cmd()
        .args(["update", "1", "--status", "completed", "--progress", "5"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "requested status Completed was changed to Started because progress is 5/10",
        ));
}

#[test]
fn test_status_override_notification_uses_updated_title() {
    let cli = TestCli::new();
    cli.cmd()
        .args([
            "add",
            "--title",
            "OldTitle",
            "--media-type",
            "series",
            "--status",
            "started",
        ])
        .assert()
        .success();
    cli.cmd()
        .args(["update", "1", "--progress-total", "10"])
        .assert()
        .success();

    cli.cmd()
        .args([
            "update",
            "1",
            "--title",
            "NewTitle",
            "--status",
            "completed",
            "--progress",
            "5",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "NewTitle: requested status Completed was changed to Started",
        ));
}

#[test]
fn test_first_match_works_without_tty_and_requires_flag() {
    let cli = TestCli::new();

    for title in ["MatchA", "MatchB"] {
        cli.cmd()
            .args([
                "add",
                "--title",
                title,
                "--media-type",
                "film",
                "--status",
                "planned",
            ])
            .assert()
            .success();
    }

    cli.cmd()
        .args(["increment", "--first-match"])
        .assert()
        .success()
        .stdout(predicate::str::contains("MatchB"));

    cli.cmd()
        .args(["increment"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--first-match"));

    cli.cmd()
        .args(["search", "Match", "--first-match"])
        .assert()
        .success()
        .stdout(predicate::str::contains("MatchA"));

    cli.cmd()
        .args(["search", "Match"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--first-match"));
}

#[test]
fn test_non_tty_list_prints_all_pages() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["config", "set", "list-page-size", "1"])
        .assert()
        .success();
    for title in ["PageOne", "PageTwo"] {
        cli.cmd()
            .args([
                "add",
                "--title",
                title,
                "--media-type",
                "film",
                "--status",
                "planned",
            ])
            .assert()
            .success();
    }

    cli.cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("PageOne"))
        .stdout(predicate::str::contains("PageTwo"));
}

#[test]
fn test_completed_only_jsonl_export_can_be_imported_with_groups() {
    let cli = TestCli::new();
    cli.cmd()
        .args(["new-group", "--title", "Group", "--media-type", "series"])
        .assert()
        .success();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Child",
            "--media-type",
            "series",
            "--status",
            "completed",
            "--parent-id",
            "1",
        ])
        .assert()
        .success();

    let export_path = cli.path().join("completed.jsonl");
    cli.cmd()
        .args([
            "export",
            "--format",
            "jsonl",
            "--completed-only",
            "--output",
            export_path.to_str().unwrap(),
        ])
        .assert()
        .success();

    let restored = TestCli::new();
    let import_path = restored.path().join("completed.jsonl");
    std::fs::copy(&export_path, &import_path).unwrap();
    restored
        .cmd()
        .args(["import", import_path.to_str().unwrap()])
        .assert()
        .success();
    restored
        .cmd()
        .args(["list", "--list-display-mode", "all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Child"));
}

#[test]
fn test_tag_set_cannot_be_combined_with_add_or_remove() {
    let cli = TestCli::new();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Tagged",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["tag", "1", "--set", "one", "--add", "two"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "--set cannot be combined with --add or --remove",
        ));
}

#[test]
fn test_zero_rating_is_not_treated_as_unrated() {
    let cli = TestCli::new();
    cli.cmd()
        .args([
            "add",
            "--title",
            "Zero",
            "--media-type",
            "film",
            "--status",
            "planned",
        ])
        .assert()
        .success();

    cli.cmd()
        .args(["--rating-mode", "stars5", "rate", "1", "--concept", "0"])
        .assert()
        .success();
    cli.cmd()
        .args(["--rating-mode", "stars5", "show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("0/5"));
}

#[test]
fn test_config_get_does_not_create_data_file() {
    let cli = TestCli::new();

    cli.cmd()
        .args(["config", "get", "rating-display"])
        .assert()
        .success();

    assert!(!cli.path().join("media_list.json").exists());
}
