use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle,
    protocol::{wl_display::WlDisplay, wl_registry},
};

struct State;
impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        _state: &mut Self,
        _: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            println!("[{}] {} (v{})", name, interface, version);
        }
    }
}

fn main() {
    let conn: Connection = Connection::connect_to_env().expect("could not connect to env");
    let disp: WlDisplay = conn.display();
    let mut event_queue: EventQueue<State> = conn.new_event_queue();
    let qh = event_queue.handle();
    let _registry = disp.get_registry(&qh, ());
    event_queue.roundtrip(&mut State).unwrap();
}
