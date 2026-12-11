//! Active Support's `Hash#extract!` on the Ruby target: the shared
//! contract (`tests/support/hash_extract_bang.rs`) runs on the emitted
//! tree, each call goes through `ActiveSupport.hash_extract!`, and the calls
//! that are other methods keep theirs: a value with its own `extract!`
//! reached through an untyped receiver, strong params' `extract!` and
//! Jbuilder's `json.extract!`. The native run is
//! `tests/hash_extract_bang_spinel.rs`.

#[path = "support/emit_and_run.rs"]
mod emit_and_run;
#[path = "support/hash_extract_bang.rs"]
mod contract;

use roundhouse::project::BuildTarget;

#[test]
fn emitted_extract_matches_rails() {
    let run = emit_and_run::real_blog()
        .write("app/models/extract_probe.rb", contract::SOURCE)
        .run_ruby(contract::CASES);
    run.assert_passes();
    assert_eq!(run.stdout, contract::EXPECTED);
    let emitted = std::fs::read_to_string(run.emitted.join("app/models/extract_probe.rb")).expect("emitted probe");
    contract::assert_lowered(&emitted);
}

/// The helper sends a receiver that is not a plain Hash its own method.
#[test]
fn another_receivers_extract_answers_through_the_helper() {
    let run = emit_and_run::real_blog()
        .write("app/models/extract_probe.rb", contract::SOURCE)
        .write(
            "app/models/own_extract.rb",
            "class OwnExtract\n  def extract!(*keys)\n    \"own \" + keys.join(\",\")\n  end\nend\n",
        )
        .run_ruby("puts ExtractProbe.untyped(OwnExtract.new, [\"k\", \"j\"])\n");
    run.assert_passes();
    assert_eq!(run.stdout, "own k,j\n");
}

/// Strong params' `extract!` and Jbuilder's are not Active Support's.
#[test]
fn params_and_jbuilder_extract_keep_their_calls() {
    let (tree, _) = emit_and_run::real_blog()
        .edit(
            "app/controllers/articles_controller.rb",
            "  private\n",
            "  def picked\n    picked = params.require(:article).extract!(:title)\n    render plain: picked.to_s\n  end\n\n  private\n",
        )
        .edit(
            "config/routes.rb",
            "  root \"articles#index\"\n",
            "  root \"articles#index\"\n  get \"picked\" => \"articles#picked\"\n",
        )
        .write("app/views/articles/picked.json.jbuilder", "json.extract! @article, :id, :title\n")
        .emit(BuildTarget::Ruby);
    let mut sources = String::new();
    for dir in ["app/controllers", "app/views"] {
        for entry in walk(&tree.join(dir)) {
            sources.push_str(&std::fs::read_to_string(entry).unwrap_or_default());
        }
    }
    assert!(!sources.contains("ActiveSupport.hash_extract!("), "{sources}");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path));
        } else {
            out.push(path);
        }
    }
    out
}
