slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, VerticalBox } from "std-widgets.slint";
    export component AppWindow inherits Window {
        title: "summon";
        width: 600px;
        height: 400px;
        forward-focus: search;
        in property <[string]> results: ["Firefox", "Steam", "Discord", "Task Scheduler"];

        VerticalBox {
            alignment: start;
            search := LineEdit {
                placeholder-text: "Search apps";
            }
            for name in results: Text {
                text: name;
            }
        }
    }
}

fn main() {
    let window = AppWindow::new().unwrap();
    window.run().unwrap();
}
