use leptos::ev::MouseEvent;
use leptos::prelude::*;
use thaw::*;
use wasm_bindgen::{prelude::*, JsValue};
use icondata_ai::{AiCloseOutlined, AiFullscreenOutlined, AiMinusOutlined};

#[wasm_bindgen(inline_js = "export function invokeCommand(command, args) { return window.__TAURI__.core.invoke(command, args); }")]
extern "C" {
    #[wasm_bindgen(js_name = invokeCommand)]
    fn invoke_command(command: &str, args: JsValue);
}

#[component]
pub fn TitleBar() -> impl IntoView {
    let drag_start = RwSignal::new(None::<(i32, i32)>);
    let run_window_action = move |action: &str| {
        let args = js_sys::Object::new();
        js_sys::Reflect::set(&args, &JsValue::from_str("action"), &JsValue::from_str(action)).ok();
        invoke_command("window_action", args.into());
    };
    let titlebar_mouse_down = move |ev: MouseEvent| drag_start.set(Some((ev.client_x(), ev.client_y())));
    let titlebar_mouse_move = move |ev: MouseEvent| {
        if ev.buttons() != 1 {
            drag_start.set(None);
            return;
        }
        if let Some((x, y)) = drag_start.get_untracked() {
            if (ev.client_x() - x).abs() > 3 || (ev.client_y() - y).abs() > 3 {
                drag_start.set(None);
                run_window_action("start_dragging");
            }
        }
    };
    let titlebar_mouse_up = move |_| drag_start.set(None);
    let titlebar_double_click = move |ev: MouseEvent| {
        ev.stop_propagation();
        drag_start.set(None);
        run_window_action("toggle_maximize");
    };
    let stop_titlebar_event = move |ev: MouseEvent| ev.stop_propagation();
    let minimize = move |ev: MouseEvent| {
        ev.stop_propagation();
        run_window_action("minimize");
    };
    let toggle_maximize = move |ev: MouseEvent| {
        ev.stop_propagation();
        run_window_action("toggle_maximize");
    };
    let close = move |ev: MouseEvent| {
        ev.stop_propagation();
        run_window_action("close");
    };

    view! {
        <Flex class="title-bar" justify=FlexJustify::SpaceBetween align=FlexAlign::Center on:mousedown=titlebar_mouse_down on:mousemove=titlebar_mouse_move on:mouseup=titlebar_mouse_up on:dblclick=titlebar_double_click>
            <Flex class="status" vertical=true justify=FlexJustify::Center>
                <Text class="name">"WSLC"</Text>
                <Text class="scope">"local"</Text>
            </Flex>
            <Flex class="controls" align=FlexAlign::Center gap=FlexGap::Small on:mousedown=stop_titlebar_event>
                <Icon class="icon" icon=AiMinusOutlined width="14px" height="14px" on_click=minimize />
                <Icon class="icon" icon=AiFullscreenOutlined width="14px" height="14px" on_click=toggle_maximize />
                <Icon class="icon close" icon=AiCloseOutlined width="14px" height="14px" on_click=close />
            </Flex>
        </Flex>
    }
}
