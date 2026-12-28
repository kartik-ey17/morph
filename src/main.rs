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

// Application state.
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

// Handle global registry events.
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

// These interfaces don't require event handling from us.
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
                    // BGRA: white, fully opaque.
                    pixels[index..index + 4]
                        .copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }
}

// Handle events from our layer surface.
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
                // Acknowledge the configuration sent by KWin.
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
    // Connect to the Wayland compositor.
    let connection = Connection::connect_to_env()
        .expect("Failed to connect to Wayland");

    let mut event_queue = connection.new_event_queue();
    let qh = event_queue.handle();

    // Discover and bind the required interfaces.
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

    // Retrieve the interfaces we bound.
    let compositor = state.compositor.as_ref()
        .expect("wl_compositor unavailable");

    let layer_shell = state.layer_shell.as_ref()
        .expect("Layer shell unavailable");

    // Create a Wayland surface.
    let surface = compositor.create_surface(&qh, ());

    // Assign the surface a wallpaper/background role.
    let layer_surface = layer_shell.get_layer_surface(
        &surface,
        None,
        Layer::Background,
        "morph".to_string(),
        &qh,
        (),
    );

    // Stretch the surface across the entire output.
    layer_surface.set_size(0, 0);

    layer_surface.set_anchor(
        Anchor::Top
            | Anchor::Bottom
            | Anchor::Left
            | Anchor::Right,
    );

    // Don't reserve desktop space.
    layer_surface.set_exclusive_zone(-1);

    // Apply the initial layer-shell configuration.
    // This commit intentionally has no graphical buffer.
    surface.commit();

    println!("Waiting for KWin configuration...");

    // Wait until KWin tells us the surface dimensions.
    while !state.configured {
        event_queue
            .blocking_dispatch(&mut state)
            .expect("Wayland event dispatch failed");
    }
    // Get the dimensions assigned by KWin.
    let width = state.width;
    let height = state.height;

    println!("Creating {width}x{height} pixel buffer...");

    // Four bytes per pixel.
    let stride = width * 4;
    let size = stride * height;

    // Create a temporary file to back our shared memory.
    let mut file = tempfile::tempfile()
        .expect("Failed to create temporary file");

    // Allocate the required space.
    file.set_len(size as u64)
        .expect("Failed to allocate shared memory");

    // Generate a completely black image.
    // Each pixel is BGRA: blue, green, red, alpha.
    let mut pixels = vec![0u8; size as usize];

    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 0, 255]);
    }
    let apple = [
        "       _",
        "     .' `.",
        "      `-",
        "    .-''''-.",
        "  .'        '",
        " /            \\",
        "|              |",
        "|              |",
        " \\            /",
        "  '.        .'",
        "    '-....-'",
    ];
    let scale = 4;
    let char_width = 8 * scale;
    let char_height = 8 * scale;

    let apple_width = apple.iter()
        .map(|line| line.len())
        .max()
        .unwrap() as u32 * char_width;

    let apple_height = apple.len() as u32 * char_height;

    let start_x = (width - apple_width) / 2;
    let start_y = (height - apple_height) / 2;

    for (row, line) in apple.iter().enumerate() {
        for (col, character) in line.chars().enumerate() {
            if character == ' ' {
                continue;
            }

            draw_char(
                &mut pixels,
                width,
                height,
                character,
                (start_x + col as u32 * char_width) as i32,
                (start_y + row as u32 * char_height) as i32,
                scale,
            );
        }
    }
    // Write the pixels into our shared-memory file.
    file.write_all(&pixels)
        .expect("Failed to write pixel data");

    // Create a Wayland shared-memory pool.
    let shm = state.shm.as_ref()
        .expect("wl_shm unavailable");

    let pool = shm.create_pool(
        file.as_fd(),
        size as i32,
        &qh,
        (),
    );

    // Create a buffer from the pool.
    let buffer = pool.create_buffer(
        0,
        width as i32,
        height as i32,
        stride as i32,
        wl_shm::Format::Argb8888,
        &qh,
        (),
    );

    // The buffer retains its pool, so we can destroy the pool object.
    pool.destroy();

    // Attach the buffer to our surface.
    surface.attach(Some(&buffer), 0, 0);

    // Tell KWin to display the new content.
    surface.commit();

    // Keep the backing file and buffer alive.
    state.shm_file = Some(file);
    state.buffer = Some(buffer);

    println!("MORPH is now displaying its first image!");

    // Keep the application alive to maintain the wallpaper.
    loop {
        event_queue
            .blocking_dispatch(&mut state)
            .expect("Wayland event dispatch failed");
    }
println!("MORPH surface successfully configured!");
}
