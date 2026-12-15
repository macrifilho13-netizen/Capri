//! Shell principal da aplicação desktop Capri.
//!
//! A camada de apresentação projeta estado explícito e emite intents locais.
//! Nenhuma view implementa regras de domínio, policy ou acesso à infraestrutura.

use capri_application::ApplicationRuntime;
use gpui::prelude::*;
use gpui::{
    div, App, Context, FocusHandle, Focusable, QuitMode, Render, TitlebarOptions, Window,
    WindowOptions,
};

/// Rotas disponíveis no shell inicial. São destinos de apresentação, não
/// representam funcionalidades de backend já implementadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapriRoute {
    #[default]
    Home,
    Conversations,
    Tools,
    Skills,
    Agents,
    Settings,
}

impl CapriRoute {
    const ALL: [Self; 6] = [
        Self::Home,
        Self::Conversations,
        Self::Tools,
        Self::Skills,
        Self::Agents,
        Self::Settings,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "Início",
            Self::Conversations => "Conversas",
            Self::Tools => "Ferramentas",
            Self::Skills => "Skills",
            Self::Agents => "Agentes",
            Self::Settings => "Configurações",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Home => "Visão geral da aplicação.",
            Self::Conversations => {
                "A área de conversas será disponibilizada em uma missão posterior."
            }
            Self::Tools => {
                "O catálogo e a execução controlada de ferramentas serão implementados posteriormente."
            }
            Self::Skills => {
                "A inspeção e o gerenciamento de Skills serão implementados posteriormente."
            }
            Self::Agents => "A orquestração de agentes será implementada posteriormente.",
            Self::Settings => {
                "As configurações serão disponibilizadas conforme os serviços forem implementados."
            }
        }
    }
}

/// Estado de apresentação distinto para telas sem backend nesta missão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewState {
    Empty,
    Loading,
    Error,
}

impl ViewState {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Empty => "Ainda não há conteúdo",
            Self::Loading => "Carregando",
            Self::Error => "Não foi possível carregar",
        }
    }

    pub const fn message(self) -> &'static str {
        match self {
            Self::Empty => "Quando esta área estiver disponível, o conteúdo aparecerá aqui.",
            Self::Loading => "Aguarde enquanto a operação é concluída.",
            Self::Error => "O conteúdo não está disponível. Tente novamente mais tarde.",
        }
    }
}

/// Tokens semânticos iniciais. Cores são mantidas neutras e o conteúdo não
/// depende exclusivamente de cor para comunicar estado.
pub mod design_tokens {
    pub const SPACE_1: f32 = 4.0;
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_3: f32 = 12.0;
    pub const SPACE_4: f32 = 16.0;
    pub const SPACE_5: f32 = 24.0;
    pub const SPACE_6: f32 = 32.0;

    pub const SIDEBAR_WIDTH: f32 = 232.0;
    pub const CONTENT_MAX_WIDTH: f32 = 960.0;

    pub const FONT_BODY: f32 = 14.0;
    pub const FONT_CAPTION: f32 = 12.0;
    pub const FONT_TITLE: f32 = 24.0;
    pub const FONT_SECTION: f32 = 18.0;
}

/// Shell GPUI com navegação lateral persistente e região principal de conteúdo.
pub struct CapriRootView {
    runtime: ApplicationRuntime,
    route: CapriRoute,
    focus_handle: FocusHandle,
}

impl CapriRootView {
    /// Cria o shell no estado inicial de navegação.
    pub fn new(runtime: ApplicationRuntime, cx: &mut Context<Self>) -> Self {
        Self {
            runtime,
            route: CapriRoute::Home,
            focus_handle: cx.focus_handle(),
        }
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }

    fn navigate(&mut self, route: CapriRoute, window: &mut Window, cx: &mut Context<Self>) {
        self.route = route;
        window.focus(&self.focus_handle);
        cx.notify();
    }

    fn render_navigation(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.route;
        div()
            .flex()
            .flex_col()
            .w(design_tokens::SIDEBAR_WIDTH)
            .h_full()
            .gap(design_tokens::SPACE_2)
            .p(design_tokens::SPACE_4)
            .border_r_1()
            .border_color(gpui::rgb(0x3a3a3a))
            .child(
                div()
                    .text_size(design_tokens::FONT_TITLE)
                    .font_weight(gpui::FontWeight::BOLD)
                    .pb(design_tokens::SPACE_4)
                    .child(self.product_name()),
            )
            .children(CapriRoute::ALL.into_iter().map(|route| {
                let active = route == selected;
                div()
                    .id(("navigation", route.label()))
                    .w_full()
                    .px(design_tokens::SPACE_3)
                    .py(design_tokens::SPACE_2)
                    .rounded_md()
                    .cursor_pointer()
                    .when(active, |this| this.bg(gpui::rgb(0x303030)))
                    .text_color(if active {
                        gpui::rgb(0xffffff)
                    } else {
                        gpui::rgb(0xc8c8c8)
                    })
                    .child(route.label())
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |this, _event, window, cx| {
                            this.navigate(route, window, cx);
                        }),
                    )
            }))
    }

    fn render_content(&self) -> impl IntoElement {
        let route = self.route;
        div()
            .flex_1()
            .h_full()
            .p(design_tokens::SPACE_6)
            .child(
                div()
                    .max_w(design_tokens::CONTENT_MAX_WIDTH)
                    .flex()
                    .flex_col()
                    .gap(design_tokens::SPACE_4)
                    .child(
                        div()
                            .text_size(design_tokens::FONT_TITLE)
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(route.label()),
                    )
                    .child(
                        div()
                            .text_size(design_tokens::FONT_BODY)
                            .text_color(gpui::rgb(0xb8b8b8))
                            .child(route.description()),
                    )
                    .when(route != CapriRoute::Home, |this| {
                        this.child(
                            div()
                                .mt(design_tokens::SPACE_4)
                                .p(design_tokens::SPACE_4)
                                .rounded_md()
                                .border_1()
                                .border_color(gpui::rgb(0x454545))
                                .child(ViewState::Empty.title())
                                .child(
                                    div()
                                        .pt(design_tokens::SPACE_2)
                                        .text_size(design_tokens::FONT_BODY)
                                        .child(ViewState::Empty.message()),
                                ),
                        )
                    }),
            )
    }
}

impl Focusable for CapriRootView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CapriRootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_row()
            .track_focus(&self.focus_handle)
            .child(self.render_navigation(window, cx))
            .child(self.render_content())
    }
}

/// Inicializa o runtime e executa o ciclo de vida da aplicação GPUI.
pub fn run() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let runtime = ApplicationRuntime::start();
            let window_options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Capri".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(window_options, move |_window, cx| {
                cx.new(|cx| CapriRootView::new(runtime, cx))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestApp;

    #[test]
    fn gpui_can_create_the_capri_root_view() {
        let mut app = TestApp::new();
        let window = app.open_window(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        assert_eq!(window.read(|view, _| view.product_name()), "Capri");
        assert_eq!(window.read(|view, _| view.route), CapriRoute::Home);
    }

    #[test]
    fn all_navigation_routes_have_distinct_labels() {
        let labels = CapriRoute::ALL.map(CapriRoute::label);
        for (index, label) in labels.iter().enumerate() {
            assert!(!label.is_empty());
            assert!(!labels[..index].contains(label));
        }
    }

    #[test]
    fn every_non_home_route_exposes_an_explicit_empty_state() {
        for route in CapriRoute::ALL {
            if route != CapriRoute::Home {
                assert!(!route.description().is_empty());
                assert!(!ViewState::Empty.title().is_empty());
                assert!(!ViewState::Empty.message().is_empty());
            }
        }
    }

    #[test]
    fn loading_and_error_states_are_not_conflated_with_empty() {
        assert_ne!(ViewState::Empty.title(), ViewState::Loading.title());
        assert_ne!(ViewState::Empty.title(), ViewState::Error.title());
        assert_ne!(ViewState::Loading.message(), ViewState::Error.message());
    }
}
