//! The page around the stage: panels, buttons, the pointer, the keys, and the clock.

use crate::camera::Camera;
use crate::drag::Drag;
use crate::gl::Stage;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Document, Element, HtmlCanvasElement, KeyboardEvent, PointerEvent, Response, Window,
};

fn window() -> Window {
    web_sys::window().expect("this runs in a browser")
}

pub fn document() -> Document {
    window().document().expect("a window has a page")
}

/// Add an element with a class and a text to `parent`.
pub fn add(parent: &Element, kind: &str, class: &str, text: &str) -> Result<Element, JsValue> {
    let element = document().create_element(kind)?;
    element.set_class_name(class);
    element.set_text_content(Some(text));
    parent.append_child(&element)?;
    Ok(element)
}

/// Call `act` each time `name` happens at `target`, for as long as the page lives.
pub fn on<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    act: impl Fn(E) + 'static,
) {
    let act = Closure::<dyn Fn(web_sys::Event)>::new(move |event: web_sys::Event| {
        act(event.unchecked_into());
    });
    let _ = target.add_event_listener_with_callback(name, act.as_ref().unchecked_ref());
    act.forget();
}

/// A button. It works by mouse, touch and keyboard, because the browser makes it.
pub fn button(parent: &Element, text: &str, act: impl Fn() + 'static) -> Result<Element, JsValue> {
    let button = add(parent, "button", "", text)?;
    button.set_attribute("type", "button")?;
    on::<web_sys::Event>(&button, "click", move |_| act());
    Ok(button)
}

/// Does the reader ask for less motion?
pub fn less_motion() -> bool {
    let query = window().match_media("(prefers-reduced-motion: reduce)");
    query.ok().flatten().is_some_and(|q| q.matches())
}

/// Read a file beside the page.
pub async fn fetch_text(name: &str) -> Result<String, JsValue> {
    let answer: Response = JsFuture::from(window().fetch_with_str(name))
        .await?
        .dyn_into()?;
    if !answer.ok() {
        return Err(format!("{name}: {}", answer.status()).into());
    }
    let text = JsFuture::from(answer.text()?).await?;
    text.as_string().ok_or_else(|| "not a text".into())
}

/// The camera follows a drag, the arrow keys (up moves it up), and `+` and `-`. A finger that moves up or down still
/// scrolls the page, and two fingers still make it bigger.
pub fn steer(canvas: &HtmlCanvasElement, camera: Rc<RefCell<Camera>>) -> Result<(), JsValue> {
    canvas.set_attribute("tabindex", "0")?;
    let style = canvas.style();
    style.set_property("touch-action", "pan-y pinch-zoom")?;
    let drag: Rc<RefCell<Drag>> = Rc::default();
    let (start, view) = (drag.clone(), canvas.clone());
    on(canvas, "pointerdown", move |e: PointerEvent| {
        if e.button() == 0 {
            let at = [e.client_x(), e.client_y()];
            start.borrow_mut().begin(e.pointer_id(), at);
            let _ = view.set_pointer_capture(e.pointer_id());
        }
    });
    let (going, turned) = (drag.clone(), camera.clone());
    on(canvas, "pointermove", move |e: PointerEvent| {
        let (at, down) = ([e.client_x(), e.client_y()], e.buttons() & 1 == 1);
        let way = going.borrow_mut().go(e.pointer_id(), at, down);
        if let Some([x, y]) = way {
            turned.borrow_mut().turn(x, y);
        }
    });
    for name in ["pointerup", "pointercancel", "lostpointercapture"] {
        let end = drag.clone();
        on(canvas, name, move |e: PointerEvent| {
            end.borrow_mut().end(e.pointer_id())
        });
    }
    on(canvas, "keydown", move |e: KeyboardEvent| {
        if e.ctrl_key() || e.alt_key() || e.meta_key() {
            return; // These belong to the browser.
        }
        let mut camera = camera.borrow_mut();
        match e.key().as_str() {
            "ArrowLeft" => camera.turn(-20., 0.),
            "ArrowRight" => camera.turn(20., 0.),
            "ArrowUp" => camera.turn(0., 20.),
            "ArrowDown" => camera.turn(0., -20.),
            "+" => camera.zoom(0.9),
            "-" => camera.zoom(1.1),
            _ => return,
        }
        e.prevent_default();
    });
    Ok(())
}

type Frame = Closure<dyn FnMut(f64)>;

/// Call `frame` for each picture of the screen, with the seconds since the one before (never more than 0.1).
pub fn every_frame(
    stage: Stage,
    mut frame: impl FnMut(&mut Stage, f32) + 'static,
) -> Result<(), JsValue> {
    let again: Rc<RefCell<Option<Frame>>> = Rc::default();
    let first = again.clone();
    let (mut stage, mut before) = (stage, None);
    *first.borrow_mut() = Some(Closure::new(move |now: f64| {
        let passed = (now - before.unwrap_or(now)) / 1000.;
        before = Some(now);
        frame(&mut stage, passed.clamp(0., 0.1) as f32);
        if let Some(next) = again.borrow().as_ref() {
            let _ = window().request_animation_frame(next.as_ref().unchecked_ref());
        }
    }));
    let borrowed = first.borrow();
    let next = borrowed.as_ref().ok_or("no frame")?;
    window().request_animation_frame(next.as_ref().unchecked_ref())?;
    Ok(())
}
