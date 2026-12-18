use reviewdock_diff::run_diff_json;
use serde_json::{json, Value};

fn call(op: &str, value: Value) -> Value {
    serde_json::from_str(&run_diff_json(op, &value.to_string()).unwrap()).unwrap()
}

#[test]
fn real_patch_preserves_metadata_and_anchors() {
    let file = json!({"path":"new.txt","previousPath":"old.txt","change":"renamed",
      "patch":"diff --git a/old.txt b/new.txt\n--- a/old.txt\n+++ b/new.txt\n@@ -2,2 +2,2 @@\n stable\n-old\n+new\n\\ No newline at end of file\n"});
    let expanded = call(
        "expand",
        json!({"file":file,"oldContent":"top\r\nstable\r\nold","newContent":"top\nstable\nnew"}),
    );
    assert_eq!(expanded["status"], "available");
    assert_eq!(expanded["rows"][0]["source"], "full-file");
    assert_eq!(
        call(
            "github",
            json!({"row":expanded["rows"][3],"path":"new.txt","commitSha":"a"})
        ),
        json!({"provider":"github","path":"new.txt","line":3,"side":"LEFT","commitSha":"a"})
    );
    assert_eq!(
        call(
            "gitlab",
            json!({"row":expanded["rows"][2],"oldPath":"old.txt","newPath":"new.txt","baseSha":"a","startSha":"b","headSha":"c"})
        ),
        json!({"provider":"gitlab","oldPath":"old.txt","newPath":"new.txt","oldLine":2,"newLine":2,"baseSha":"a","startSha":"b","headSha":"c"})
    );
}
#[test]
fn malformed_or_unavailable_patches_have_no_anchors() {
    for (patch, reason) in [
        (
            "@@ -1,2 +1,2 @@\n a",
            "Hunk line counts do not match its header",
        ),
        (
            "@@ -9007199254740992 +1 @@\n-a\n+b",
            "Hunk line number exceeds safe integer range",
        ),
        (
            "@@ -9007199254740991 +1 @@\n-a\n+b",
            "Hunk range exceeds safe integer range",
        ),
        ("Binary files a and b differ", "binary"),
    ] {
        let out = call(
            "parse",
            json!({"path":"a","change":"modified","patch":patch}),
        );
        assert_eq!(out["reason"], reason);
        assert_eq!(out["rows"], json!([]));
    }
    assert!(call("github", json!({"row":{"kind":"added","commentable":true,"newLine":9007199254740992_u64},"path":"a","commitSha":"b"})).is_null());
}

#[test]
fn parses_repository_patch_fixtures() {
    for patch in [
        include_str!("../../../test/fixtures/diff/mixed-hunks.diff"),
        include_str!("../../../test/fixtures/diff/no-newline.diff"),
        include_str!("../../../test/fixtures/diff/rename.diff"),
    ] {
        let result = call(
            "parse",
            json!({"path":"fixture","change":"modified","patch":patch}),
        );
        assert_eq!(result["status"], "available", "{result}");
        assert!(result["rows"].as_array().unwrap().len() > 1);
    }
}
