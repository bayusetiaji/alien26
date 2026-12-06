mod audio;
mod game;
mod rng;
mod sprites;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "ALIEN 26".to_owned(),
        window_width: game::WIDTH as i32,
        window_height: game::HEIGHT as i32,
        window_resizable: false,
        high_dpi: true,
        ..Default::default()
    }
}

/// Resize the window to the game's logical size in physical pixels and
/// centre it inside the desktop work area, so it never ends up hidden
/// behind the taskbar.
#[cfg(target_os = "windows")]
fn fit_window() {
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(
            action: u32,
            param: u32,
            data: *mut core::ffi::c_void,
            update: u32,
        ) -> i32;
    }

    const SPI_GETWORKAREA: u32 = 0x0030;

    let scale = macroquad::miniquad::window::dpi_scale();
    let width = (game::WIDTH * scale).round() as i32;
    let height = (game::HEIGHT * scale).round() as i32;

    let mut area = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut area as *mut Rect as *mut core::ffi::c_void,
            0,
        )
    };
    if ok == 0 {
        return;
    }

    let work_w = area.right - area.left;
    let work_h = area.bottom - area.top;
    let x = area.left + (work_w - width).max(0) / 2;
    let y = area.top + (work_h - height).max(0) / 2;

    macroquad::miniquad::window::set_window_size(width as u32, height as u32);
    macroquad::miniquad::window::set_window_position(x as u32, y as u32);
}

#[cfg(not(target_os = "windows"))]
fn fit_window() {
    request_new_screen_size(game::WIDTH, game::HEIGHT);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = game::Game::new().await;

    // miniquad creates the initial window from physical pixels, so size it
    // once the DPI scale is known. On a 125% display this turns the
    // framebuffer into 1200x900 while the game keeps drawing in the fixed
    // 960x720 virtual space below.
    fit_window();

    loop {
        // Clamp dt so a stalled window cannot let projectiles tunnel.
        let dt = get_frame_time().min(1.0 / 30.0);
        game.update(dt);

        // With high_dpi enabled, macroquad's default projection is already
        // 960x720 logical units stretched over the physical framebuffer,
        // which is exactly the virtual screen this game draws into.
        game.draw();

        next_frame().await;
    }
}
