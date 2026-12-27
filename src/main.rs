slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, VerticalBox } from "std-widgets.slint";
    export component AppWindow inherits Window {
        title: "summon";
        width: 600px;
        height: 400px;
        forward-focus: search;
        in property <[string]> results;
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

const APPS: [&str; 4] = ["Firefox", "Steam", "Discord", "Task Scheduler"];

fn main() {
    let window = AppWindow::new().unwrap();
    let weak_window = window.as_weak();
    window.on_query_changed(move |query| {
        let app_window = weak_window.unwrap();
        let results = summon::search(&query, &APPS);
        // a. make an empty list called rows
        let mut rows = Vec::new();
        // b. go through each name in results
        for name in results {
            // c. add the name to rows, as Slint text
            rows.push(slint::SharedString::from(name));
        }
        // d. show rows in the window
        app_window.set_results(slint::ModelRc::new(slint::VecModel::from(rows)));
    });
    window.invoke_query_changed(slint::SharedString::from(""));
    window.run().unwrap();
}
