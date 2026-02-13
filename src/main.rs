use iced::{
    Alignment::Center,
    widget::{Column, button, column, text},
};

use wasmtime::{
    Config, Engine, Store,
    component::{Component, Linker, bindgen},
};

#[derive(Default)]
struct App {
    value: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Increment,
    Decrement,
}

impl App {
    pub fn view(&self) -> Column<Message> {
        // We use a column: a simple vertical layout
        column![
            // The increment button. We tell it to produce an
            // `Increment` message when pressed
            button("+").on_press(Message::Increment),
            // We show the value of the counter here
            text(self.value).size(50),
            // The decrement button. We tell it to produce a
            // `Decrement` message when pressed
            button("-").on_press(Message::Decrement),
        ]
        .align_x(Center)
        .into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Increment => {
                self.value += 1;
            }
            Message::Decrement => {
                self.value -= 1;
            }
        }
    }
}

bindgen!("little" in "./crates/comp/wit/world.wit");

fn call_add() -> anyhow::Result<()> {
    let engine = Engine::new(Config::new().wasm_component_model(true))?;

    // Load the pre-built component (already compiled with component-model support)
    let bytes = std::fs::read("crates/comp/target/wasm32-wasip1/release/little.wasm")?;
    
    // Create our component directly from the bytes
    let component = Component::from_binary(&engine, &bytes)?;
    let mut store = Store::new(&engine, ());
    let linker = Linker::new(&engine);
    // host::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
    let little = Little::instantiate(&mut store, &component, &linker)?;
    let result = little.interface0.call_add(&mut store, 10.0, 20.0)?;
    println!("  ✓ add(10, 20) = {}", result);

    Ok(())
}

fn main() -> iced::Result {
    call_add().expect("failed to call add function in component");
    
    iced::run(App::update, App::view)
}
