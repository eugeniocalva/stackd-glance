//! The Mac. The work is done in mac/glance.swift, with Apple's public functions only.

use std::{
    ffi::{CStr, c_char, c_void},
    sync::LazyLock,
};
use tauri::{AppHandle, WebviewWindow};

use super::Raw;

unsafe extern "C" {
    fn glance_read() -> *mut c_char;
    fn glance_locale() -> *mut c_char;
    fn glance_uptime() -> f64;
    fn glance_login(set: i32) -> bool;
    fn glance_sound(bytes: *const u8, count: usize);
    fn glance_glow(alpha: f32, rgb: u32, ms: u32);
    fn glance_blink(rgb: u32);
    fn glance_card(window: *mut c_void, width: f64, height: f64);
    fn glance_close_card();
    fn glance_round(window: *mut c_void);
    fn free(p: *mut c_void);
}

fn take(p: *mut c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    let text = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    text
}

pub fn read() -> Raw {
    serde_json::from_str(&take(unsafe { glance_read() })).unwrap_or_default()
}

pub fn locale() -> String {
    take(unsafe { glance_locale() })
}

pub fn uptime() -> f64 {
    unsafe { glance_uptime() }
}

/// The menu bar colours the eye by itself.
pub fn light_bar() -> bool {
    false
}

pub fn login(_: &AppHandle, set: Option<bool>) -> bool {
    unsafe { glance_login(set.map_or(-1, i32::from)) }
}

pub fn sound() {
    static BELL: LazyLock<Vec<u8>> = LazyLock::new(super::bell);
    unsafe { glance_sound(BELL.as_ptr(), BELL.len()) }
}

pub fn glow(alpha: f32, rgb: u32, ms: u32) {
    unsafe { glance_glow(alpha, rgb, ms) }
}

pub fn blink(rgb: u32) {
    unsafe { glance_blink(rgb) }
}

pub fn place_card(card: &WebviewWindow, width: f64, height: f64) {
    if let Ok(window) = card.ns_window() {
        unsafe { glance_card(window, width, height) }
    }
}

pub fn close_card() {
    unsafe { glance_close_card() }
}

pub fn round(window: &WebviewWindow) {
    if let Ok(window) = window.ns_window() {
        unsafe { glance_round(window) }
    }
}
