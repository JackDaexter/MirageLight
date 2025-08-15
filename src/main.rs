use base64::{engine::general_purpose, Engine as _};
use dioxus::prelude::*;
use dioxus::prelude::*;
use image::{DynamicImage, ImageBuffer, ImageFormat, Rgb, RgbImage};
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::sync::mpsc;

use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Simple {}
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { id: "hero",
            img { src: HEADER_SVG, id: "header" }
            div { id: "links",
                a { href: "https://dioxuslabs.com/learn/0.6/", "📚 Learn Dioxus" }
                a { href: "https://dioxuslabs.com/awesome", "🚀 Awesome Dioxus" }
                a { href: "https://github.com/dioxus-community/", "📡 Community Libraries" }
                a { href: "https://github.com/DioxusLabs/sdk", "⚙️ Dioxus Development Kit" }
                a { href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus",
                    "💫 VSCode Extension"
                }
                a { href: "https://discord.gg/XgGxMSkvUM", "👋 Community Discord" }
            }
        }
    }
}

#[component]
fn Simple() -> Element {
    let mut is_streaming = use_signal(|| false);
    let mut frame = use_signal(String::new);
    let mut camera_thread: Signal<Option<thread::JoinHandle<()>>> = use_signal(|| None);

    let mut coroutine = use_coroutine(|mut rx: UnboundedReceiver<String>| {
        to_owned![frame];
        async move {
            while let Some(new_frame) = rx.try_next().unwrap() {
                frame.set(new_frame);
            }
        }
    });

    let start_camera = move |_| {
        if is_streaming() {
            return;
        }
        is_streaming.set(true);
        let tx = coroutine;
        let camera_handle = thread::spawn(move || {
            let index = CameraIndex::Index(0);
            let requested =
                RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
            let mut camera = Camera::new(index, requested).expect("Failed to open camera");

            loop {
                if let Ok(buffer) = camera.frame() {
                    let img_resolution = buffer.resolution();
                    let mut buf = Cursor::new(Vec::new());
                    let img = ImageBuffer::from_raw(
                        img_resolution.width(),
                        img_resolution.height(),
                        buffer.buffer().to_vec(),
                    )
                    .unwrap();
                    DynamicImage::ImageRgb8(img)
                        .write_to(&mut buf, ImageFormat::Jpeg)
                        .unwrap();
                    let base64_img = general_purpose::STANDARD.encode(buf.into_inner());
                    let full_base64 = format!("data:image/jpeg;base64,{}", base64_img);
                    tx.send(full_base64);
                } else {
                    println!("Failed to capture frame");
                }
                thread::sleep(std::time::Duration::from_millis(30)); // ~30 FPS
            }
        });

        camera_thread.set(Some(camera_handle));
    };

    let stop_camera = move |_| {
        is_streaming.set(false);
        if let Some(handle) = camera_thread.take() {
            // The thread will exit gracefully when the channel is closed.
            handle.join().expect("Failed to join camera thread");
        }
        frame.set(String::new()); // Clear the image
    };

    rsx! {
        div { style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100vh;",
            h1 { "Webcam Stream" }
            div { style: "border: 1px solid black; width: 640px; height: 480px; margin-bottom: 10px;",
                if !frame().is_empty() {
                    img { src: "{frame}", width: "640", height: "480" }
                }
            }
            div {
                if !is_streaming() {
                    button { onclick: start_camera, "Play" }
                } else {
                    button { onclick: stop_camera, "Stop" }
                }
            }
        }
    }
}
