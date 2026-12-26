slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, VerticalBox } from "std-widgets.slint";
    export component AppWindow inherits Window {
        title: "summon";
        width: 600px;
        height: 400px;
        forward-focus: search;
        in property <[string]> results: ["Firefox", "Steam", "Discord", "Task Scheduler"];
        callback query-changed(string);

        VerticalBox {
            alignment: start;
            search := LineEdit {
                placeholder-text: "Search apps";
                edited(text) => {
                    root.query-changed(text);
                }
            }
            for name in results: Text {
                text: name;
            }
        }
    }
}

fn main() {
    let window = AppWindow::new().unwrap();
    window.on_query_changed(|query| {
        let result = summon::score(&query, "Steam");
        println!("{query}: {result:?}");
    });
    window.run().unwrap();
}
