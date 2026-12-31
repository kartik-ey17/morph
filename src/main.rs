mod canvas;
mod apple;
mod renderer;

use apple::AppleShape;
use canvas::{Canvas, Cell};

use std::{
    io::Write,
};

use font8x8::{BASIC_FONTS, UnicodeFonts};

use wayland_client::protocol::wl_buffer;

use std::{
    os::fd::AsFd,
};

use wayland_client::protocol::{
    wl_shm,
    wl_shm_pool,
};

use wayland_client::{
    protocol::{wl_compositor, wl_registry, wl_surface},
    Connection,
    Dispatch,
    QueueHandle,
};

use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1,
    zwlr_layer_surface_v1,
};
use zwlr_layer_shell_v1::Layer;
use zwlr_layer_surface_v1::Anchor;

struct AppState {
    compositor: Option<wl_compositor::WlCompositor>,
    layer_shell: Option<zwlr_layer_shell_v1::ZwlrLayerShellV1>,
    configured: bool,
    shm: Option<wl_shm::WlShm>,
    buffer: Option<wl_buffer::WlBuffer>,
    shm_file: Option<std::fs::File>,
    width: u32,
    height: u32,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    let compositor =
                        registry.bind::<wl_compositor::WlCompositor, _, _>(
                            name,
                            version.min(6),
                            qh,
                            (),
                        );

                    state.compositor = Some(compositor);
                    println!("Bound wl_compositor");
                }
                "wl_shm" => {
                    let shm = registry.bind::<wl_shm::WlShm, _, _>(
                        name,
                        version.min(2),
                        qh,
                        (),
                    );

                    state.shm = Some(shm);
                    println!("Bound wl_shm");
                }
                "zwlr_layer_shell_v1" => {
                    let layer_shell =
                        registry.bind::<
                            zwlr_layer_shell_v1::ZwlrLayerShellV1,
                            _,
                            _,
                        >(
                            name,
                            version.min(5),
                            qh,
                            (),
                        );

                    state.layer_shell = Some(layer_shell);
                    println!("Bound layer-shell");
                }

                _ => {}
            }
        }
    }
}

wayland_client::delegate_noop!(
    AppState: ignore wl_compositor::WlCompositor
);

wayland_client::delegate_noop!(
    AppState: ignore wl_shm_pool::WlShmPool
);

wayland_client::delegate_noop!(
    AppState: ignore wl_buffer::WlBuffer
);

wayland_client::delegate_noop!(
    AppState: ignore zwlr_layer_shell_v1::ZwlrLayerShellV1
);

wayland_client::delegate_noop!(
    AppState: ignore wl_surface::WlSurface
);

wayland_client::delegate_noop!(
    AppState: ignore wl_shm::WlShm
);

fn draw_char(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    character: char,
    x: i32,
    y: i32,
    scale: u32,
) {
    let Some(glyph) = BASIC_FONTS.get(character) else {
        return;
    };

    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..8 {
            if bits & (1 << col) == 0 {
                continue;
            }

            for sy in 0..scale {
                for sx in 0..scale {
                    let px = x + (col * scale + sx) as i32;
                    let py = y + (row as u32 * scale + sy) as i32;

                    if px < 0 || py < 0 {
                        continue;
                    }
                    if px >= width as i32 || py >= height as i32 {
                        continue;
                    }

                    let index = ((py as u32 * width + px as u32) * 4) as usize;
                    pixels[index..index + 4]
                        .copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()>
    for AppState
{
    fn event(
        state: &mut Self,
        layer_surface: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                layer_surface.ack_configure(serial);

                state.width = width;
                state.height = height;
                println!("KWin configured MORPH:");
                println!("Width: {width}");
                println!("Height: {height}");

                state.configured = true;
            }

            zwlr_layer_surface_v1::Event::Closed => {
                println!("KWin closed the layer surface.");
            }

            _ => {}
        }
    }
}

fn main() {
    let connection = Connection::connect_to_env()
        .expect("Failed to connect to Wayland");

    let mut event_queue = connection.new_event_queue();
    let qh = event_queue.handle();

    let display = connection.display();
    let _registry = display.get_registry(&qh, ());

    let mut state = AppState {
        compositor: None,
        layer_shell: None,
        shm: None,
        buffer: None,
        shm_file: None,
        width: 0,
        height: 0,
        configured: false,
    };

    event_queue
        .roundtrip(&mut state)
        .expect("Failed to discover Wayland globals");

    let compositor = state.compositor.as_ref()
        .expect("wl_compositor unavailable");

    let layer_shell = state.layer_shell.as_ref()
        .expect("Layer shell unavailable");

    let surface = compositor.create_surface(&qh, ());

    let layer_surface = layer_shell.get_layer_surface(
        &surface,
        None,
        Layer::Background,
        "morph".to_string(),
        &qh,
        (),
    );

    layer_surface.set_size(0, 0);

    layer_surface.set_anchor(
        Anchor::Top
            | Anchor::Bottom
            | Anchor::Left
            | Anchor::Right,
    );

    layer_surface.set_exclusive_zone(-1);

    surface.commit();

    println!("Waiting for KWin configuration...");

    while !state.configured {
        event_queue
            .blocking_dispatch(&mut state)
            .expect("Wayland event dispatch failed");
    }
    let width = state.width;
    let height = state.height;

    println!("Creating {width}x{height} pixel buffer...");

    let stride = width * 4;
    let size = stride * height;

    let mut file = tempfile::tempfile()
        .expect("Failed to create temporary file");

    file.set_len(size as u64)
        .expect("Failed to allocate shared memory");

    let mut pixels = vec![0u8; size as usize];

    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 0, 255]);
    }
    const CELL_WIDTH: u32 = 8;
    const CELL_HEIGHT: u32 = 16;

    let grid_width = (width / CELL_WIDTH) as usize;
    let grid_height = (height / CELL_HEIGHT) as usize;

    let mut canvas = Canvas::new(grid_width, grid_height);
    let apple = AppleShape::new();

    const APPLE_WIDTH: usize = 50;
    const APPLE_HEIGHT: usize = 28;

    assert!(
        grid_width >= APPLE_WIDTH && grid_height >= APPLE_HEIGHT,
        "Display is too small for the initial apple dimensions"
    );

    let origin_x = (grid_width - APPLE_WIDTH) / 2;
    let origin_y = (grid_height - APPLE_HEIGHT) / 2;

    let apple_y = origin_y + 4;
    renderer::render_apple(
        &mut canvas,
        &apple,
        origin_x,
        origin_y,
        APPLE_WIDTH,
        APPLE_HEIGHT,
    )
    .expect("Failed to render apple geometry");
    canvas.draw_line(
        origin_x + APPLE_WIDTH/2,
        apple_y,
        origin_x + APPLE_WIDTH/2 + 1,
        apple_y - 6,
        "#",
    )
    .expect("Failed to draw apple stem");

    for y in 0..grid_height {
        for x in 0..grid_width {
            let Some(Cell::Grapheme { text, .. }) = canvas.get(x, y) else {
                continue;
            };

            let Some(character) = text.chars().next() else {
                continue;
            };

            draw_char(
                &mut pixels,
                width,
                height,
                character,
                (x as u32 * CELL_WIDTH) as i32,
                (y as u32 * CELL_HEIGHT + 4) as i32,
                1,
            );
        }
    }

    file.write_all(&pixels)
        .expect("Failed to write pixel data");

    let shm = state.shm.as_ref()
        .expect("wl_shm unavailable");

    let pool = shm.create_pool(
        file.as_fd(),
        size as i32,
        &qh,
        (),
    );

    let buffer = pool.create_buffer(
        0,
        width as i32,
        height as i32,
        stride as i32,
        wl_shm::Format::Argb8888,
        &qh,
        (),
    );

    pool.destroy();

    surface.attach(Some(&buffer), 0, 0);

    surface.commit();

    state.shm_file = Some(file);
    state.buffer = Some(buffer);

    println!("MORPH is now displaying its first image!");

    println!("MORPH surface successfully configured!");
    loop {
        event_queue
            .blocking_dispatch(&mut state)
            .expect("Wayland event dispatch failed");
    }

}
