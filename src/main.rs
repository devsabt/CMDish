
use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button, Label, Box, Orientation};

fn main() {
    let app = Application::builder()
        .application_id("com.devsabt.rustgtk")
        .build();

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("CMDish")
            .default_width(600)
            .default_height(400)
            .build();

        let container = Box::new(Orientation::Vertical, 12);

        let title = Label::new(Some("Welcome to Rust + GTK4"));

        let button = Button::with_label("Click Me");

        button.connect_clicked(|_| {
            println!("Hello from Rust!");
        });

        container.append(&title);
        container.append(&button);

        window.set_child(Some(&container));
        window.present();
    });

    app.run();
}
