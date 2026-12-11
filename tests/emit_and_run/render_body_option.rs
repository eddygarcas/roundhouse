//! `render body:` sends its value as it is: no escaping, no layout, and
//! the response's default content type (`text/plain`) unless the call
//! names one. The lowering turned `html:`, `plain:` and `json:` into the
//! runtime's positional `render(body, ...)` but left `body:` a keyword,
//! so the runtime `render`, whose body is a required positional, raised
//! `ArgumentError (given 0, expected 1)`.

use super::emit_and_run;

const ASSERTIONS: &str = r#"
def get(path)
  Main.run_rack(
    "REQUEST_METHOD" => "GET",
    "PATH_INFO" => path,
    "QUERY_STRING" => "",
    "HTTP_HOST" => "localhost",
    "rack.input" => StringIO.new("")
  )
end

status, headers, body = get("/gadgets/raw")
raise "typed status #{status} #{body.inspect}" unless status == 202
raise "typed content type #{headers.inspect}" unless headers["content-type"].to_s.start_with?("text/plain")
raise "typed body #{body.inspect}" unless body.join == "gadget"

status, headers, body = get("/gadgets/bare")
raise "bare status #{status} #{body.inspect}" unless status == 200
raise "bare content type #{headers.inspect}" unless headers["content-type"].to_s.start_with?("text/plain")
raise "bare body #{body.inspect}" unless body.join == "<b>gadget</b>"

status, headers, body = get("/gadgets/typed")
raise "explicit type status #{status} #{body.inspect}" unless status == 200
raise "explicit type #{headers.inspect}" unless headers["content-type"].to_s.start_with?("application/octet-stream")
raise "explicit type body #{body.inspect}" unless body.join == "raw"
puts "render body passed"
"#;

#[test]
fn render_body_sends_its_value_with_the_status_and_content_type() {
    let run = emit_and_run::real_blog()
        .edit(
            "config/routes.rb",
            "  root \"articles#index\"\n",
            "  root \"articles#index\"\n  get \"/gadgets/raw\" => \"gadgets#raw\"\n  get \"/gadgets/bare\" => \"gadgets#bare\"\n  get \"/gadgets/typed\" => \"gadgets#typed\"\n",
        )
        .write(
            "app/controllers/gadgets_controller.rb",
            r#"class GadgetsController < ApplicationController
  def raw
    render body: "gadget", status: 202, content_type: "text/plain"
  end

  def bare
    render body: "<b>gadget</b>"
  end

  def typed
    render body: "raw", content_type: "application/octet-stream"
  end
end
"#,
        )
        .run_ruby(ASSERTIONS);
    run.assert_passes();
    assert!(run.stdout.contains("render body passed"));
    let emitted = std::fs::read_to_string(run.emitted.join("app/controllers/gadgets_controller.rb"))
        .expect("emitted controller");
    assert!(!emitted.contains("body:"), "body: is lowered to the positional body:\n{emitted}");
    assert_eq!(emitted.matches("content_type:").count(), 3, "one content type per render:\n{emitted}");
}
