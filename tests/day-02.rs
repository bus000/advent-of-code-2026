use std::fs;
use assert_cmd::Command;

/// Test that the empty input gives a distance of 0
#[test]
fn test_part_1_empty_input() {
    Command::cargo_bin("day02_1")
        .unwrap()
        .assert()
        .success()
        .stdout(predicates::ord::eq("0\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_1_example_input_1() {
    let input = "obbvb\n";

    Command::cargo_bin("day02_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("16\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_1_example_input_2() {
    let input = "roygbv\n";

    Command::cargo_bin("day02_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("11\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_1_example_input_3() {
    let input = "vbgyor\n";

    Command::cargo_bin("day02_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("30\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_1_example_input_4() {
    let input = "vvvvvv\n";

    Command::cargo_bin("day02_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("35\n"));
}

/// Test that if we pass actual input we will compute expected output.
#[test]
fn test_part_1_actual_input() {
    let input: String = fs::read_to_string("inputs/02.txt").unwrap();

    Command::cargo_bin("day02_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("3527\n"));
}
