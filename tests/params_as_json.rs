//! `as_json` and `to_json` on a permitted params value (#2184).
//!
//! Rails' `Parameters#as_json` answers the permitted keys the request
//! provided, String-keyed: an unpermitted key is dropped, a permitted
//! key the request left out is absent, and a nested permit
//! (`tags: []`, `meta: [:a]`) stays an Array or a Hash cut to its
//! listed keys. `to_json` is the JSON of that Hash.
//!
//! The synthesized `<X>Params` class answered `as_json` with its `to_h`,
//! which holds every permitted scalar (`""` for one not provided) and no
//! nested key, and only when the helper was named `<x>_params`: a helper
//! under another name (`new_attrs`) kept `.as_json` on the class, which
//! has none ("undefined method 'as_json' for an instance of
//! WidgetParams"), and `to_json` was never lowered. Both now read the
//! class's value map, the provided permitted keys.
//!
//! The Spinel run of the same app is `tests/params_as_json_spinel.rs`.

#[path = "support/emit_and_run.rs"]
#[allow(dead_code)]
mod emit_and_run;
#[path = "support/params_as_json_app.rs"]
mod params_as_json_app;

use roundhouse::project::BuildTarget;

#[test]
fn as_json_and_to_json_answer_the_provided_permitted_keys_on_ruby() {
    params_as_json_app::app().run_test("test/controllers/probes_controller_test.rb").assert_passes();
}

/// The emitted calls, on every Ruby-family target: no `.as_json` left on
/// a params class whose `as_json` is not the request's values, and
/// `to_json` encodes the Hash.
#[test]
fn the_calls_read_the_value_map() {
    for target in [BuildTarget::Ruby, BuildTarget::Jruby, BuildTarget::Spinel] {
        let (emitted, _) = params_as_json_app::app().emit(target);
        let controller = std::fs::read_to_string(emitted.join("app/controllers/probes_controller.rb")).expect("emitted controller");
        assert!(controller.contains("self.new_attrs.to_h"), "{target:?}:\n{controller}");
        assert!(controller.contains("self.nested_attrs.to_h"), "{target:?}:\n{controller}");
        assert!(!controller.contains(".as_json"), "{target:?}:\n{controller}");
        assert!(!controller.contains(".to_json"), "{target:?}:\n{controller}");
    }
}

/// A helper that returns one of two different permit lists has no one
/// params class: its `as_json` is not rewritten as either class's.
#[test]
fn a_helper_branching_between_two_lists_is_not_read_as_either() {
    let controller = r#"class ProbesController < ApplicationController
  def flat
    render json: new_attrs.as_json
  end

  private

  def new_attrs
    if params[:wide]
      params.require(:probe).permit(:name, :kind)
    else
      params.require(:probe).permit(:name)
    end
  end
end
"#;
    let app = emit_and_run::real_blog()
        .edit("config/routes.rb", "  root \"articles#index\"\n", "  root \"articles#index\"\n  post \"probes/flat\", to: \"probes#flat\"\n")
        .write("app/controllers/probes_controller.rb", controller);
    let (emitted, _) = app.emit(BuildTarget::Ruby);
    let out = std::fs::read_to_string(emitted.join("app/controllers/probes_controller.rb")).expect("emitted controller");
    assert!(!out.contains("self.new_attrs.to_h"), "{out}");
}
