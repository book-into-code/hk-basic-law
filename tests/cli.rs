use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let r = Command::new(env!("CARGO_BIN_EXE_basic-law"))
        .args(args)
        .output()
        .unwrap();
    (
        r.status.code().unwrap(),
        String::from_utf8(r.stdout).unwrap(),
        String::from_utf8(r.stderr).unwrap(),
    )
}

#[test]
fn lookup_and_source_mode_support_chinese_numbers() {
    let (status, text, _) = run(&["第二十七条"]);
    assert_eq!(status, 0);
    assert!(text.contains("第27条") && text.contains("罢工"));
    let (status, text, _) = run(&["rust", "附件二"]);
    assert_eq!(status, 0);
    assert!(text.contains("条文!(附件二") && text.contains("立法会 =>"));
}

#[test]
fn full_reading_includes_every_entry_once() {
    let (status, text, _) = run(&["全文"]);
    assert_eq!(status, 0);
    assert_eq!(
        text.matches("官网　https://www.basiclaw.gov.hk/sc/basiclaw/")
            .count(),
        164
    );
    assert!(text.starts_with("序言"));
    assert!(text.find("第160条　").unwrap() < text.find("附件三　在香港实施的全国性法律").unwrap());
}

#[test]
fn list_chapters_and_actor_queries() {
    assert!(run(&["目录"]).1.contains("第九章"));
    assert!(run(&["章", "四"]).1.contains("第104条"));
    assert!(run(&["actor", "行政长官", "义务"]).1.contains("第49条"));
    assert!(run(&["搜索", "通讯", "秘密"]).1.contains("第30条"));
}

#[test]
fn unmet_condition_is_successful_evaluation() {
    let (status, yes, _) = run(&["run", "government", "40", "30", "50", "20"]);
    assert_eq!(status, 0);
    assert!(yes.contains("达到普通表决门槛"));
    let (status, no, _) = run(&["演算", "member", "40", "30", "50", "20"]);
    assert_eq!(status, 0);
    assert!(no.contains("未达普通表决门槛"));
}

#[test]
fn malformed_inputs_return_exit_code_two() {
    for args in [
        &["run", "member", "40"][..],
        &["第161条"],
        &["annex", "0"],
        &["run", "unknown"],
        &["演算", "government", "40", "41", "50", "30"],
        &["run", "chief", "40", "20", "2", "1", "0"],
        &["run", "reserve", "1", "-3"],
        &["run", "ballot", "4294967296"],
    ] {
        let (status, stdout, err) = run(args);
        assert_eq!(status, 2, "{args:?}");
        assert!(stdout.is_empty() && err.contains("错误"));
    }
}
