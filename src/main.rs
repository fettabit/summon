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
        callback hide-requested();

        VerticalBox {
            alignment: start;
            search := LineEdit {
                placeholder-text: "Search apps";
                edited(text) => {
                    root.query-changed(text);
                }
                key-pressed(event) => {
                    if (event.text == Key.Escape) {
                        root.hide-requested();
                        return EventResult.accept;
                    }
                    return EventResult.reject;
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
    // a. make a second weak handle, called weak_for_hide
    let weak_for_hide = window.as_weak();
    window.on_hide_requested(move || {
        // b. get the window from weak_for_hide, call it app_window
        let app_window = weak_for_hide.unwrap();
        // c. hide it
        app_window.hide().unwrap();
    });
    window.invoke_query_changed(slint::SharedString::from(""));
    window.run().unwrap();
}
