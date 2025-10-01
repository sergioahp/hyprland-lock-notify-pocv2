use wayland_client::{protocol::wl_registry, Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_hyprland::lock_notify::v1::client::{
    hyprland_lock_notification_v1, hyprland_lock_notifier_v1,
};

struct App {
    notifier: Option<hyprland_lock_notifier_v1::HyprlandLockNotifierV1>,
    notification: Option<hyprland_lock_notification_v1::HyprlandLockNotificationV1>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for App {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _udata: &(),
        _conn: &Connection,
        qh: &QueueHandle<App>,
    ) {
        if let wl_registry::Event::Global { name, interface, version } = event {
            // Bind when the Hyprland lock notifier global is advertised
            if interface
                == hyprland_lock_notifier_v1::HyprlandLockNotifierV1::interface().name
            {
                let notifier: hyprland_lock_notifier_v1::HyprlandLockNotifierV1 =
                    registry.bind(name, version.min(1), qh, ());
                let notif = notifier.get_lock_notification(qh, ());
                state.notifier = Some(notifier);
                state.notification = Some(notif);
            }
        }
    }
}

impl Dispatch<hyprland_lock_notification_v1::HyprlandLockNotificationV1, ()> for App {
    fn event(
        _state: &mut Self,
        _obj: &hyprland_lock_notification_v1::HyprlandLockNotificationV1,
        event: hyprland_lock_notification_v1::Event,
        _udata: &(),
        _conn: &Connection,
        _qh: &QueueHandle<App>,
    ) {
        match event {
            hyprland_lock_notification_v1::Event::Locked => println!("locked"),
            hyprland_lock_notification_v1::Event::Unlocked => println!("unlocked"),
            _ => {}
        }
    }
}

// No-op delegate for objects we don't handle explicitly
wayland_client::delegate_noop!(App: hyprland_lock_notifier_v1::HyprlandLockNotifierV1);

fn main() {
    // Connect to the compositor and set up the event queue
    let conn = Connection::connect_to_env().expect("connect to Wayland");
    let display = conn.display();
    let mut event_queue = conn.new_event_queue();
    let qh = event_queue.handle();

    // Advertise wl_registry so we can bind the Hyprland global
    let _registry = display.get_registry(&qh, ());
    let mut app = App { notifier: None, notification: None };

    // Process initial globals & create our notification object
    event_queue.roundtrip(&mut app).unwrap();

    if app.notification.is_none() {
        eprintln!("hyprland_lock_notifier_v1 not available on this compositor");
        return;
    }

    // Print events forever (Locked may arrive immediately if already locked)
    loop {
        event_queue.blocking_dispatch(&mut app).unwrap();
    }
}