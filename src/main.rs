slint::slint! {
    #[edition = "1.19"]
    export component AppWindow inherits Window {
        title: "summon";
        width: 600px;
        height: 400px;

        Text {
            text: "Hello from summon";
        }
    }
}

fn main() {
    let window = AppWindow::new().unwrap();
    window.run().unwrap();
}
