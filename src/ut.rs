use macroquad::miniquad::conf::{LinuxBackend, LinuxX11Gl, Platform, WaylandDecorations};
use std::path::PathBuf;
use macroquad::prelude::*;
fn detect_ubuntu_touch() -> Option<String> {
    if let Ok(app_id) = std::env::var("APP_ID") {
        if !app_id.is_empty() {
            let pkg = app_id
                .split('_')
                .next()
                .filter(|p| !p.is_empty())
                .unwrap_or("grandprix.thierrydurand");
            return Some(pkg.to_owned());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if exe.starts_with("/opt/click.ubuntu.com") {
            return Some("grandprix.thierrydurand".to_owned());
        }
    }
    None
}

fn configure_mesa_cache(pkg_id: &str) {
    if std::env::var_os("MESA_SHADER_CACHE_DIR").is_some() {
        return;
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|h| PathBuf::from(h).join(".cache"))
        });
    if let Some(base_dir) = base {
        let cache_dir = base_dir.join(pkg_id).join("mesa_shader_cache");
        let _ = std::fs::create_dir_all(&cache_dir);
        std::env::set_var("MESA_SHADER_CACHE_DIR", &cache_dir);
    }
}

fn parse_bool_env(name: &str) -> Option<bool> {
    match std::env::var(name).ok()?.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn env_or_dash(name: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "-".to_owned())
}

pub fn window_conf() -> Conf {
    // Exécuté avant l'initialisation EGL/Mesa : redirige le cache shaders vers le dossier
    // autorisé par AppArmor sans passer par un script wrapper launch.sh.
    let ut_pkg = detect_ubuntu_touch();
    let _is_ubuntu_touch = ut_pkg.is_some();
    if let Some(ref pkg) = ut_pkg {
        configure_mesa_cache(pkg);
    }

    let backend_mode = std::env::var("RV_BACKEND")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let (linux_backend, linux_x11_gl, backend_label) = match backend_mode.as_str() {
        "wayland" => (
            LinuxBackend::WaylandOnly,
            LinuxX11Gl::EGLOnly,
            "wayland-only",
        ),
        "x11-egl" => (LinuxBackend::X11Only, LinuxX11Gl::EGLOnly, "x11-egl"),
        "x11-glx" => (
            LinuxBackend::X11Only,
            LinuxX11Gl::GLXWithEGLFallback,
            "x11-glx",
        ),
        _ => (
            LinuxBackend::WaylandWithX11Fallback,
            LinuxX11Gl::EGLWithGLXFallback,
            "wayland+x11-egl-fallback",
        ),
    };

    let decor_mode = std::env::var("RV_WAYLAND_DECOR")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let (wayland_decorations, decor_label) = match decor_mode.as_str() {
        "miniquad" => (
            WaylandDecorations::ServerWithMiniquadFallback,
            "server+miniquad",
        ),
        "libdecor" => (
            WaylandDecorations::ServerWithLibDecorFallback,
            "server+libdecor",
        ),
        _ => (WaylandDecorations::ServerOnly, "server-only"),
    };

    let high_dpi = parse_bool_env("RV_HIGH_DPI").unwrap_or(true);
    let fullscreen = parse_bool_env("RV_FULLSCREEN").unwrap_or(true); // force fullscreen (hide topbar on UT)

    eprintln!(
        "grandprix env: backend={} decor={} high_dpi={} fullscreen={} APP_ID={} DISPLAY={} WAYLAND_DISPLAY={} MIR_SOCKET={} XDG_SESSION_TYPE={} MESA_SHADER_CACHE_DIR={}",
        backend_label,
        decor_label,
        high_dpi,
        fullscreen,
        env_or_dash("APP_ID"),
        env_or_dash("DISPLAY"),
        env_or_dash("WAYLAND_DISPLAY"),
        env_or_dash("MIR_SOCKET"),
        env_or_dash("XDG_SESSION_TYPE"),
        env_or_dash("MESA_SHADER_CACHE_DIR"),
    );

    Conf {
        window_title: "Grand Prix".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi,
        fullscreen,
        window_resizable: false,
        sample_count: 4,
        platform: Platform {
            // WaylandDecorations::ServerOnly évite libdecor (absent sur Ubuntu Touch 24.04),
            // qui provoquait la panique `assertion failed: !display.xdg_toplevel.is_null()`.
            linux_backend,
            linux_x11_gl,
            wayland_decorations,
            linux_wm_class: "grandprix",
            ..Default::default()
        },
        ..Default::default()
    }
}

