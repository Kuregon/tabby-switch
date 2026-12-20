use wayland_client::globals::GlobalListContents;
use wayland_client::{
    globals::registry_queue_init, protocol::wl_registry, Connection, Dispatch, EventQueue,
    QueueHandle,
};

use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

#[derive(Default, Clone)]
pub struct Window {
    pub title: String,
    pub app_id: String,
    initial_done: bool,
}

pub struct WaylandAdapter {
    connection: Connection,
    _queue: EventQueue<State>,
    seat: WlSeat,
    windows: Vec<(ZwlrForeignToplevelHandleV1, Window)>,
}

impl WaylandAdapter {
    pub fn connect() -> Self {
        let connection = Connection::connect_to_env().unwrap();
        let (globals, mut queue) = registry_queue_init::<State>(&connection).unwrap();
        let queue_handle = queue.handle();

        let manager = globals
            .bind::<ZwlrForeignToplevelManagerV1, _, _>(&queue_handle, 1..=3, ())
            .unwrap();
        let seat = globals
            .bind::<WlSeat, _, _>(&queue_handle, 1..=9, ())
            .unwrap();
        let mut state = State::default();

        const MAX_INITIAL_ROUNDTRIPS: usize = 10;
        for _ in 0..MAX_INITIAL_ROUNDTRIPS {
            queue.roundtrip(&mut state).unwrap();

            let windows_ready = !state.windows.is_empty()
                && state.windows.iter().all(|(_, window)| window.initial_done);

            if windows_ready {
                break;
            }
        }

        manager.stop();
        while !state.finished {
            queue.blocking_dispatch(&mut state).unwrap();
        }

        Self {
            connection,
            _queue: queue,
            seat,
            windows: state.windows,
        }
    }

    pub fn windows(&self) -> &[(ZwlrForeignToplevelHandleV1, Window)] {
        &self.windows
    }

    pub fn activate(&self, index: usize) {
        if let Some((handle, _)) = self.windows.get(index) {
            handle.activate(&self.seat);
            let _ = self.connection.flush();
        }
    }
}

#[derive(Default)]
struct State {
    windows: Vec<(ZwlrForeignToplevelHandleV1, Window)>,
    finished: bool,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for State {
    wayland_client::event_created_child!(State, ZwlrForeignToplevelManagerV1, [
        zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ()),
    ]);

    fn event(
        state: &mut Self,
        _: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } => {
                state.windows.push((toplevel, Window::default()));
            }
            zwlr_foreign_toplevel_manager_v1::Event::Finished => {
                state.finished = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for State {
    fn event(
        state: &mut Self,
        handle: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some((_, window)) = state.windows.iter_mut().find(|(h, _)| h == handle) else {
            return;
        };
        match event {
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => window.title = title,
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => window.app_id = app_id,
            zwlr_foreign_toplevel_handle_v1::Event::Done => window.initial_done = true,
            _ => {}
        }
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        _state: &mut Self,
        _proxy: &WlSeat,
        _event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // We don't do anything with seat events
    }
}
