use std::fs;
use assert_cmd::Command;

/// Test that if we pass no lines we will get back 0.
#[test]
fn test_part_1_empty_input() {
    Command::cargo_bin("day01_1")
        .unwrap()
        .assert()
        .success()
        .stdout(predicates::ord::eq("1\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_1_example_input() {
    let input = concat!(
        "57\n",
        "57\n",
        "55\n",
        "57\n",
        "76\n",
        "78\n",
        "57\n",
        "45\n",
        "43\n",
        "78\n",
        "43\n",
        "76\n",
        "43\n",
        "78\n",
        "57\n",
        "45\n",
        "57\n",
        "76\n",
        "43\n",
        "43\n",
        "76\n"
    );

    Command::cargo_bin("day01_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("186276\n"));
}

/// Test that if we pass actual input we will compute expected output.
#[test]
fn test_part_1_actual_input() {
    let input: String = fs::read_to_string("inputs/01.txt").unwrap();

    Command::cargo_bin("day01_1")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("128108430\n"));
}

/// Test that if we pass no lines we will get back 0.
#[test]
fn test_part_2_empty_input() {
    Command::cargo_bin("day01_2")
        .unwrap()
        .assert()
        .success()
        .stdout(predicates::ord::eq("1\n"));
}

/// Test that if we pass example input we will generate expected output.
#[test]
fn test_part_2_example_input() {
    let input = concat!(
        "57\n",
        "57\n",
        "55\n",
        "57\n",
        "76\n",
        "78\n",
        "57\n",
        "45\n",
        "43\n",
        "78\n",
        "43\n",
        "76\n",
        "43\n",
        "78\n",
        "57\n",
        "45\n",
        "57\n",
        "76\n",
        "43\n",
        "43\n",
        "76\n"
    );

    Command::cargo_bin("day01_2")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("193050\n"));
}

/// Test that if we pass actual input we will compute expected output.
#[test]
fn test_part_2_actual_input() {
    let input: String = fs::read_to_string("inputs/01.txt").unwrap();

    Command::cargo_bin("day01_2")
        .unwrap()
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicates::ord::eq("511511116\n"));
}
