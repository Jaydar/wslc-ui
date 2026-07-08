use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use thaw::*;
use wasm_bindgen::{prelude::*, JsCast};

use crate::view::{ContainersView, ImagesView, NetworksView, VolumesView};
use crate::widget::TitleBar;

#[wasm_bindgen(inline_js = "export function prefersDarkTheme() { return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches; } export function watchSystemTheme(callback) { const query = window.matchMedia('(prefers-color-scheme: dark)'); const listener = event => callback(event.matches); query.addEventListener('change', listener); return () => query.removeEventListener('change', listener); } export function showWindowWhenReady() { window.setTimeout(() => window.__TAURI__.core.invoke('window_action', { action: 'show' }), 0); }")]
extern "C" {
    #[wasm_bindgen(js_name = prefersDarkTheme)]
    fn prefers_dark_theme() -> bool;
    #[wasm_bindgen(js_name = watchSystemTheme)]
    fn watch_system_theme(callback: &js_sys::Function) -> js_sys::Function;
    #[wasm_bindgen(js_name = showWindowWhenReady)]
    fn show_window_when_ready();
}

#[component]
pub fn App() -> impl IntoView {
    let system_dark = prefers_dark_theme();
    show_window_when_ready();
    let theme = RwSignal::new(if system_dark { Theme::dark() } else { Theme::light() });
    let watch_theme = Closure::<dyn FnMut(bool)>::new(move |value| {
        theme.set(if value { Theme::dark() } else { Theme::light() });
    });
    let _ = watch_system_theme(watch_theme.as_ref().unchecked_ref());
    watch_theme.forget();
    let selected = RwSignal::new(Some("containers".to_string()));
    view! {
        <ConfigProvider theme>
            <Router>
                <Layout position=LayoutPosition::Absolute>
                    <TitleBar/>
                    <Layout has_sider=true>
                        <LayoutSider>
                            <NavDrawer selected_value=selected>
                                <NavItem value=Signal::derive(|| "containers".to_string()) href=Signal::derive(|| "/containers".to_string())>"Containers"</NavItem>
                                <NavItem value=Signal::derive(|| "volumes".to_string()) href=Signal::derive(|| "/volumes".to_string())>"Volumes"</NavItem>
                                <NavItem value=Signal::derive(|| "networks".to_string()) href=Signal::derive(|| "/networks".to_string())>"Networks"</NavItem>
                                <NavItem value=Signal::derive(|| "images".to_string()) href=Signal::derive(|| "/images".to_string())>"Images"</NavItem>
                            </NavDrawer>
                        </LayoutSider>
                        <Layout>
                            <Routes fallback=|| view! { <ContainersView/> }>
                                <Route path=path!("") view=ContainersView/>
                                <Route path=path!("/containers") view=ContainersView/>
                                <Route path=path!("/volumes") view=VolumesView/>
                                <Route path=path!("/networks") view=NetworksView/>
                                <Route path=path!("/images") view=ImagesView/>
                            </Routes>
                        </Layout>
                    </Layout>
                </Layout>
            </Router>
        </ConfigProvider>
    }
}
