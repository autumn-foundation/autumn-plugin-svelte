//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

use std::path::Path;

use smop::prelude::*;

/// Fails when `examples/islands/` differs from the committed bundle.
fn bundle_unchanged(root: &Path) -> Result<()> {
    let status = sh::cmd("git")
        .args(["status", "--porcelain", "--", "examples/islands"])
        .dir(root)
        .output()?;
    ensure!(
        status.trim().is_empty(),
        "the example bundle is stale: rebuild it in frontend/ and commit examples/islands/\n{status}"
    );
    Ok(())
}

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &["doc", "--locked", "--no-deps"],
        )],
    },
    Task {
        name: "test",
        about: "Run the tests: unit, integration and doc tests.",
        steps: &[Step::Cargo(&["test", "--locked"])],
    },
    Task {
        name: "browser",
        about: "Run the Chromium tests one at a time. Screenshots of failures go to target/system-tests/.",
        steps: &[Step::Cargo(&[
            "test",
            "--locked",
            "--test",
            "browser",
            "--",
            "--ignored",
            "--test-threads=1",
        ])],
    },
    Task {
        name: "msrv",
        about: "Check the library on the MSRV toolchain (1.97).",
        steps: &[Step::Toolchain("1.97", &["check", "--locked", "--lib"])],
    },
    Task {
        name: "bundle-check",
        about: "Build the example bundle in frontend/ and fail when it differs from the committed one.",
        steps: &[
            Step::CmdIn("frontend", "npm", &["ci"]),
            Step::CmdIn("frontend", "npm", &["run", "build"]),
            Step::Run("bundle-unchanged", bundle_unchanged),
        ],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "doc",
    "test",
    "browser",
    "msrv",
    "bundle-check",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["pre-commit"];
