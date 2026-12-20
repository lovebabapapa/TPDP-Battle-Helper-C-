use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn run_with_timeout(mut cmd: Command, secs: u64) -> std::process::ExitStatus {
    let mut child = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn app");
    let start = Instant::now();
    loop {
        match child.try_wait().expect("try_wait") {
            Some(status) => return status,
            None => {
                if start.elapsed() > Duration::from_secs(secs) {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("app did not exit within {} s", secs);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

#[test]
fn cli_self_test_and_page_dumps() {
    let exe = env!("CARGO_BIN_EXE_tpdp-battle-helper");
    let manifest = env!("CARGO_MANIFEST_DIR");
    let out: PathBuf = std::env::temp_dir().join("tpdp_battle_helper_smoke");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();

    let json = out.join("selftest.json");
    let mut cmd = Command::new(exe);
    cmd.current_dir(manifest)
        .args(["--self-test", json.to_str().unwrap()]);
    let status = run_with_timeout(cmd, 30);
    assert!(status.success(), "self-test exit: {:?}", status);
    let txt = std::fs::read_to_string(&json).expect("self-test json");
    assert!(txt.contains("\"version\": 1"), "{}", txt);
    let passed = txt.matches("\"passed\": true").count();
    assert_eq!(passed, 3, "self-test steps failed:\n{}", txt);

    let pages = out.join("pages");
    let mut cmd = Command::new(exe);
    cmd.current_dir(manifest)
        .args(["--dump-pages", pages.to_str().unwrap()]);
    let status = run_with_timeout(cmd, 30);
    assert!(status.success(), "dump-pages exit: {:?}", status);
    for name in [
        "picker.png",
        "battle_main.png",
        "battle_move.png",
        "overworld.png",
        "battle_main_manual.png",
    ] {
        let p = pages.join(name);
        let meta = std::fs::metadata(&p).unwrap_or_else(|_| panic!("missing {}", p.display()));
        assert!(meta.len() > 8000, "{} is too small: {} bytes", name, meta.len());
    }
}
