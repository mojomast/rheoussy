use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_analyze_and_demo() {
    let mut cmd = Command::cargo_bin("rheo").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(contains("Analyze"))
        .stdout(contains("demo"));
}

#[test]
fn demo_runs_non_interactively() {
    let mut cmd = Command::cargo_bin("rheo").unwrap();
    cmd.arg("demo");
    cmd.assert()
        .success()
        .stdout(contains("Rheo consistency report"))
        .stdout(contains("Demo case 3"));
}

#[test]
fn analyze_sauce_lumpy_outputs_correction() {
    let mut cmd = Command::cargo_bin("rheo").unwrap();
    cmd.args([
        "analyze",
        "--recipe",
        "sauce",
        "--symptom",
        "lumpy",
        "--technique",
        "whisked",
        "--temp",
        "82",
        "--ingredients",
        "milk 500g, flour 35g, butter 35g",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Flow model"))
        .stdout(contains("Correction plan"))
        .stdout(contains("lumps"));
}

#[test]
fn analyze_dough_tough_outputs_viscoelastic_advice() {
    let mut cmd = Command::cargo_bin("rheo").unwrap();
    cmd.args([
        "analyze",
        "--recipe",
        "dough",
        "--symptom",
        "tough",
        "--technique",
        "kneaded",
        "--ingredients",
        "bread flour 500g, water 325g, salt 10g",
        "--hydration",
        "65",
        "--protein",
        "12.5",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("viscoelastic"))
        .stdout(contains("elastic network"));
}

#[test]
fn no_args_in_ci_falls_back_to_demo_report() {
    let mut cmd = Command::cargo_bin("rheo").unwrap();
    cmd.assert()
        .success()
        .stdout(contains("Demo case 1"))
        .stdout(contains("Rheo consistency report"));
}
