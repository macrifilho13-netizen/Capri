//! Shell principal da aplicação desktop Capri.
//!
//! A camada de apresentação projeta estado explícito e emite intents locais.
//! Nenhuma view implementa regras de domínio, policy ou acesso à infraestrutura.

#![forbid(unsafe_code)]

use capri_application::ApplicationRuntime;
use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, FocusHandle, Focusable, KeyBinding, QuitMode, Render, Role, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowOptions, actions, div, px, rgb, size,
};

actions!(capri_shell, [Tab, TabPrev, ActivateFocusedRoute]);

/// Rotas disponíveis no shell inicial. São destinos de apresentação, não
/// representam funcionalidades de backend já implementadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapriRoute {
    #[default]
    Home,
    Conversations,
    Providers,
    Tools,
    Skills,
    Agents,
    ComputerUse,
    Operations,
}

impl CapriRoute {
    const ALL: [Self; 8] = [
        Self::Home,
        Self::Conversations,
        Self::Providers,
        Self::Tools,
        Self::Skills,
        Self::Agents,
        Self::ComputerUse,
        Self::Operations,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "Início",
            Self::Conversations => "Conversas",
            Self::Providers => "Provedores",
            Self::Tools => "Ferramentas",
            Self::Skills => "Skills",
            Self::Agents => "Agentes",
            Self::ComputerUse => "Computer Use",
            Self::Operations => "Painel operacional",
        }
    }

    pub const fn accessibility_id(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Conversations => "conversations",
            Self::Providers => "providers",
            Self::Tools => "tools",
            Self::Skills => "skills",
            Self::Agents => "agents",
            Self::ComputerUse => "computer-use",
            Self::Operations => "operations",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Home => "Visão geral da aplicação.",
            Self::Conversations => {
                "A área de conversas será disponibilizada em uma missão posterior."
            }
            Self::Providers => "As conexões com provedores serão implementadas na missão M0007.",
            Self::Tools => {
                "O catálogo e a execução controlada de ferramentas serão implementados posteriormente."
            }
            Self::Skills => {
                "A inspeção e o gerenciamento de Skills serão implementados posteriormente."
            }
            Self::Agents => "A orquestração de agentes será implementada posteriormente.",
            Self::ComputerUse => "A interação controlada com a interface será implementada nas missões M0013 e M0014.",
            Self::Operations => "O painel operacional será implementado na missão M0015.",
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

/// Tokens visuais semânticos usados pelo shell M0006.
pub mod design_tokens {
    pub const SPACE_1: f32 = 4.0;
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_3: f32 = 12.0;
    pub const SPACE_4: f32 = 16.0;
    pub const SPACE_5: f32 = 24.0;
    pub const SPACE_6: f32 = 32.0;

    pub const SIDEBAR_WIDTH: f32 = 232.0;
    pub const CONTEXT_WIDTH: f32 = 256.0;
    pub const CONTENT_MAX_WIDTH: f32 = 960.0;
    pub const WINDOW_MIN_WIDTH: f32 = 760.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 520.0;
    pub const CONTENT_GUTTER: f32 = 24.0;

    pub const FONT_CAPTION: f32 = 12.0;
    pub const FONT_BODY: f32 = 14.0;
    pub const FONT_SECTION: f32 = 18.0;
    pub const FONT_TITLE: f32 = 24.0;

    pub const APP_BACKGROUND: u32 = 0x10141b;
    pub const SIDEBAR_BACKGROUND: u32 = 0x171d27;
    pub const PANEL_BACKGROUND: u32 = 0x1d2633;
    pub const BORDER: u32 = 0x425268;
    pub const TEXT_PRIMARY: u32 = 0xf5f7fa;
    pub const TEXT_SECONDARY: u32 = 0xc3ccda;
    pub const NAV_ACTIVE: u32 = 0x243d5b;
    pub const FOCUS_RING: u32 = 0x4ea1ff;
    pub const ERROR: u32 = 0xffb4ab;
    pub const LOADING: u32 = 0xa9c7ff;
    pub const SUCCESS: u32 = 0xa6d6b2;
}

/// Shell GPUI com navegação, conteúdo principal e contexto lateral.
pub struct CapriRootView {
    runtime: ApplicationRuntime,
    route: CapriRoute,
    view_state: ViewState,
    focus_handle: FocusHandle,
    navigation_focus: [FocusHandle; 8],
}

impl CapriRootView {
    /// Recebe o runtime já composto pela camada de aplicação.
    pub fn new(runtime: ApplicationRuntime, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let navigation_focus = std::array::from_fn(|index| {
            cx.focus_handle()
                .tab_index(index as isize + 1)
                .tab_stop(true)
        });
        window.focus(&navigation_focus[0], cx);

        Self {
            runtime,
            route: CapriRoute::Home,
            view_state: ViewState::Empty,
            focus_handle,
            navigation_focus,
        }
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }

    fn select_route(&mut self, route: CapriRoute, cx: &mut Context<Self>) {
        self.route = route;
        self.view_state = ViewState::Empty;
        cx.notify();
    }

    /// Atualiza o estado visual projetado para a rota atual.
    ///
    /// O dono da entidade deve notificar a view depois de aplicar o evento.
    pub fn set_view_state(&mut self, state: ViewState) {
        self.view_state = state;
    }

    fn route_index(route: CapriRoute) -> usize {
        CapriRoute::ALL
            .iter()
            .position(|candidate| *candidate == route)
            .unwrap_or(0)
    }

    fn focused_navigation_route(&self, window: &Window) -> Option<CapriRoute> {
        CapriRoute::ALL
            .iter()
            .copied()
            .find(|route| self.navigation_focus[Self::route_index(*route)].is_focused(window))
    }

    fn activate_focused_route(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(route) = self.focused_navigation_route(window) {
            self.select_route(route, cx);
        }
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.route;
        div()
            .id("primary-navigation")
            .debug_selector(|| "primary-navigation".to_string())
            .role(Role::Navigation)
            .accessibility_id("capri.navigation")
            .aria_label("Navegação principal")
            .flex()
            .flex_col()
            .w(px(design_tokens::SIDEBAR_WIDTH))
            .h_full()
            .gap(px(design_tokens::SPACE_2))
            .p(px(design_tokens::SPACE_4))
            .bg(rgb(design_tokens::SIDEBAR_BACKGROUND))
            .border_r_1()
            .border_color(rgb(design_tokens::BORDER))
            .child(
                div()
                    .id("brand")
                    .role(Role::Heading)
                    .aria_level(1)
                    .text_size(px(design_tokens::FONT_TITLE))
                    .font_weight(gpui::FontWeight::BOLD)
                    .pb(px(design_tokens::SPACE_4))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(self.product_name()),
            )
            .children(
                CapriRoute::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(index, route)| {
                        let active = route == selected;
                        let focus = self.navigation_focus[index].clone();
                        let accessible_name = if active {
                            format!("{} — selecionado", route.label())
                        } else {
                            route.label().to_string()
                        };

                        div()
                            .id(("navigation-item", index))
                            .debug_selector(|| format!("navigation-item-{index}"))
                            .accessibility_id(SharedString::from(format!(
                                "capri.navigation.{}",
                                route.accessibility_id()
                            )))
                            .track_focus(&focus)
                            .role(Role::Button)
                            .aria_label(SharedString::from(accessible_name))
                            .aria_selected(active)
                            .aria_keyshortcuts("Enter Space")
                            .w_full()
                            .px(px(design_tokens::SPACE_3))
                            .py(px(design_tokens::SPACE_2))
                            .rounded_md()
                            .cursor_pointer()
                            .when(active, |this| this.bg(rgb(design_tokens::NAV_ACTIVE)))
                            .border_1()
                            .border_color(rgb(design_tokens::SIDEBAR_BACKGROUND))
                            .focus_visible(|style| {
                                style.border_color(rgb(design_tokens::FOCUS_RING))
                            })
                            .text_color(rgb(if active {
                                design_tokens::TEXT_PRIMARY
                            } else {
                                design_tokens::TEXT_SECONDARY
                            }))
                            .child(route.label())
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.select_route(route, cx);
                            }))
                    }),
            )
    }

    fn render_state_panel(&self, state: ViewState) -> impl IntoElement {
        let (accent, symbol) = match state {
            ViewState::Empty => (design_tokens::TEXT_SECONDARY, "○"),
            ViewState::Loading => (design_tokens::LOADING, "…"),
            ViewState::Error => (design_tokens::ERROR, "!"),
        };

        div()
            .id("view-state-panel")
            .debug_selector(|| "view-state-panel".to_string())
            .role(Role::Group)
            .accessibility_id("capri.view-state")
            .aria_label(SharedString::from(state.title()))
            .aria_description(SharedString::from(state.message()))
            .w_full()
            .mt(px(design_tokens::SPACE_4))
            .p(px(design_tokens::SPACE_4))
            .rounded_md()
            .border_1()
            .border_color(rgb(design_tokens::BORDER))
            .bg(rgb(design_tokens::PANEL_BACKGROUND))
            .flex()
            .flex_col()
            .gap(px(design_tokens::SPACE_2))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(design_tokens::SPACE_2))
                    .child(div().text_color(rgb(accent)).child(symbol))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(state.title()),
                    ),
            )
            .child(
                div()
                    .text_size(px(design_tokens::FONT_BODY))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(state.message()),
            )
    }

    fn render_content(&self) -> impl IntoElement {
        let route = self.route;
        div()
            .id("main-content")
            .debug_selector(|| "main-content".to_string())
            .role(Role::Main)
            .accessibility_id("capri.main")
            .aria_label("Conteúdo principal")
            .flex_1()
            .h_full()
            .p(px(design_tokens::CONTENT_GUTTER))
            .child(
                div()
                    .max_w(px(design_tokens::CONTENT_MAX_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(design_tokens::SPACE_4))
                    .child(
                        div()
                            .id("page-heading")
                            .role(Role::Heading)
                            .aria_level(2)
                            .text_size(px(design_tokens::FONT_TITLE))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(route.label()),
                    )
                    .child(
                        div()
                            .text_size(px(design_tokens::FONT_BODY))
                            .text_color(rgb(design_tokens::TEXT_SECONDARY))
                            .child(route.description()),
                    )
                    .when(route != CapriRoute::Home, |this| {
                        this.child(self.render_state_panel(self.view_state))
                    }),
            )
    }

    fn render_context(&self) -> impl IntoElement {
        div()
            .id("context-panel")
            .debug_selector(|| "context-panel".to_string())
            .role(Role::Complementary)
            .accessibility_id("capri.context")
            .aria_label("Contexto da tela")
            .w(px(design_tokens::CONTEXT_WIDTH))
            .h_full()
            .p(px(design_tokens::SPACE_4))
            .bg(rgb(design_tokens::SIDEBAR_BACKGROUND))
            .border_l_1()
            .border_color(rgb(design_tokens::BORDER))
            .flex()
            .flex_col()
            .gap(px(design_tokens::SPACE_3))
            .child(
                div()
                    .id("context-heading")
                    .role(Role::Heading)
                    .aria_level(2)
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Contexto"),
            )
            .child(
                div()
                    .text_size(px(design_tokens::FONT_BODY))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(self.route.label()),
            )
            .child(
                div()
                    .text_size(px(design_tokens::FONT_CAPTION))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("A estrutura contextual será preenchida pelas próximas missões."),
            )
    }
}

impl Focusable for CapriRootView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CapriRootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("capri-root")
            .role(Role::Application)
            .aria_label("Capri")
            .size_full()
            .flex()
            .flex_row()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &Tab, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &TabPrev, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|view, _: &ActivateFocusedRoute, window, cx| {
                view.activate_focused_route(window, cx);
            }))
            .bg(rgb(design_tokens::APP_BACKGROUND))
            .text_color(rgb(design_tokens::TEXT_PRIMARY))
            .child(self.render_navigation(cx))
            .child(self.render_content())
            .child(self.render_context())
    }
}

/// Inicializa o runtime e executa o ciclo de vida da aplicação GPUI.
pub fn run() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let runtime = ApplicationRuntime::start();
            cx.bind_keys([
                KeyBinding::new("tab", Tab, None),
                KeyBinding::new("shift-tab", TabPrev, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
            ]);

            let initial_bounds = Bounds::centered(None, size(px(1100.0), px(720.0)), cx);
            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(initial_bounds)),
                window_min_size: Some(size(
                    px(design_tokens::WINDOW_MIN_WIDTH),
                    px(design_tokens::WINDOW_MIN_HEIGHT),
                )),
                titlebar: Some(TitlebarOptions {
                    title: Some("Capri".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(window_options, move |window, cx| {
                cx.new(|cx| CapriRootView::new(runtime, window, cx))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Keystroke, TestApp, TestAppContext, VisualContext, VisualTestContext};

    const _: () = {
        assert!(design_tokens::SIDEBAR_WIDTH >= 200.0);
        assert!(design_tokens::CONTEXT_WIDTH >= 220.0);
        assert!(design_tokens::WINDOW_MIN_WIDTH >= 720.0);
        assert!(design_tokens::WINDOW_MIN_HEIGHT >= 480.0);
    };

    #[test]
    fn gpui_can_create_the_capri_root_view() {
        let mut app = TestApp::new();
        let runtime = ApplicationRuntime::start();
        let window = app.open_window(move |window, cx| CapriRootView::new(runtime, window, cx));

        assert_eq!(window.read(|view, _| view.product_name()), "Capri");
        assert_eq!(window.read(|view, _| view.route), CapriRoute::Home);
    }

    fn linear_channel(channel: u32) -> f64 {
        let channel = f64::from(channel) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }

    fn relative_luminance(color: u32) -> f64 {
        let red = linear_channel((color >> 16) & 0xff);
        let green = linear_channel((color >> 8) & 0xff);
        let blue = linear_channel(color & 0xff);
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    fn contrast_ratio(foreground: u32, background: u32) -> f64 {
        let foreground = relative_luminance(foreground);
        let background = relative_luminance(background);
        (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05)
    }

    #[test]
    fn semantic_color_tokens_meet_wcag_contrast_thresholds() {
        let pairs = [
            (
                "primary text on app background",
                design_tokens::TEXT_PRIMARY,
                design_tokens::APP_BACKGROUND,
                4.5,
            ),
            (
                "secondary text on sidebar",
                design_tokens::TEXT_SECONDARY,
                design_tokens::SIDEBAR_BACKGROUND,
                4.5,
            ),
            (
                "secondary text on panel",
                design_tokens::TEXT_SECONDARY,
                design_tokens::PANEL_BACKGROUND,
                4.5,
            ),
            (
                "primary text on selected navigation",
                design_tokens::TEXT_PRIMARY,
                design_tokens::NAV_ACTIVE,
                4.5,
            ),
            (
                "focus ring on sidebar",
                design_tokens::FOCUS_RING,
                design_tokens::SIDEBAR_BACKGROUND,
                3.0,
            ),
            (
                "focus ring on selected navigation",
                design_tokens::FOCUS_RING,
                design_tokens::NAV_ACTIVE,
                3.0,
            ),
            (
                "error on panel",
                design_tokens::ERROR,
                design_tokens::PANEL_BACKGROUND,
                4.5,
            ),
            (
                "loading on panel",
                design_tokens::LOADING,
                design_tokens::PANEL_BACKGROUND,
                4.5,
            ),
            (
                "primary text on panel",
                design_tokens::TEXT_PRIMARY,
                design_tokens::PANEL_BACKGROUND,
                4.5,
            ),
        ];

        for (label, foreground, background, minimum) in pairs {
            let ratio = contrast_ratio(foreground, background);
            assert!(
                ratio >= minimum,
                "{label}: contrast {ratio:.2}:1 is below {minimum:.1}:1"
            );
        }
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
    fn navigation_order_is_stable_and_contains_all_six_destinations() {
        assert_eq!(CapriRoute::ALL.len(), 8);
        for (index, route) in CapriRoute::ALL.iter().enumerate() {
            assert_eq!(CapriRootView::route_index(*route), index);
        }
    }

    #[test]
    fn empty_loading_and_error_states_are_distinct() {
        let states = [ViewState::Empty, ViewState::Loading, ViewState::Error];
        for (index, state) in states.iter().enumerate() {
            assert!(!state.title().is_empty());
            assert!(!state.message().is_empty());
            for other in &states[index + 1..] {
                assert_ne!(state.title(), other.title());
                assert_ne!(state.message(), other.message());
            }
        }
    }

    #[gpui::test]
    fn view_state_updates_render_empty_loading_and_error(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|window, cx| {
            CapriRootView::new(ApplicationRuntime::start(), window, cx)
        });

        for state in [ViewState::Empty, ViewState::Loading, ViewState::Error] {
            view.update_in(cx, |view, window, _app| {
                view.route = CapriRoute::Conversations;
                view.set_view_state(state);
                window.refresh();
            });
            cx.run_until_parked();
            cx.update(|window, app| window.draw(app).clear(app));

            assert_eq!(view.read_with(cx, |view, _| view.view_state), state);
            let bounds = cx
                .debug_bounds("view-state-panel")
                .expect("view-state panel should remain rendered");
            assert!(bounds.size.width > px(0.0));
            assert!(bounds.size.height > px(0.0));
        }
    }

    #[gpui::test]
    fn accessibility_tree_exposes_stable_landmarks_and_selected_navigation(
        cx: &mut TestAppContext,
    ) {
        let (_view, cx) = cx.add_window_view(|window, cx| {
            CapriRootView::new(ApplicationRuntime::start(), window, cx)
        });

        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose an accessibility tree");

        // GPUI's debug JSON exposes AccessKit roles, labels, selected state,
        // and GPUI element provenance. Author-provided accessibility_id values
        // are applied to the native tree but are not serialized by this dump.
        assert!(tree.contains("\"role\": \"Navigation\""));
        assert!(tree.contains("\"role\": \"Main\""));
        assert!(tree.contains("\"role\": \"Complementary\""));
        assert!(tree.contains("\"label\": \"Navegação principal\""));
        assert!(tree.contains("\"label\": \"Conteúdo principal\""));
        assert!(tree.contains("\"label\": \"Contexto da tela\""));
        assert!(tree.contains("\"label\": \"Início — selecionado\""));
        assert!(tree.contains("\"selected\": true"));
        assert!(tree.contains("\"keyboard_shortcut\": \"Enter Space\""));
    }

    #[gpui::test]
    fn keyboard_navigation_visits_all_routes_and_activates_with_enter_or_space(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) = cx.add_window_view(|window, cx| {
            CapriRootView::new(ApplicationRuntime::start(), window, cx)
        });
        let window_handle = cx.window_handle();
        let first_focus = view.read_with(cx, |view, _| view.navigation_focus[0].clone());
        view.update_in(cx, |_, window, _| {
            assert!(first_focus.is_focused(window));
        });

        cx.update(|_, cx| {
            cx.bind_keys([
                KeyBinding::new("tab", Tab, None),
                KeyBinding::new("shift-tab", TabPrev, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
            ]);
        });

        let forward_routes = [
            (CapriRoute::Conversations, "enter"),
            (CapriRoute::Providers, "space"),
            (CapriRoute::Tools, "enter"),
            (CapriRoute::Skills, "space"),
            (CapriRoute::Agents, "enter"),
            (CapriRoute::ComputerUse, "space"),
            (CapriRoute::Operations, "enter"),
        ];

        for (route, activation_key) in forward_routes {
            cx.dispatch_keystroke(window_handle, Keystroke::parse("tab").unwrap());
            cx.run_until_parked();

            let index = CapriRootView::route_index(route);
            let expected_focus = view.read_with(cx, |view, _| view.navigation_focus[index].clone());
            view.update_in(cx, |_, window, _| {
                assert!(
                    expected_focus.is_focused(window),
                    "Tab should focus the {} navigation item",
                    route.label()
                );
            });

            cx.dispatch_keystroke(window_handle, Keystroke::parse(activation_key).unwrap());
            cx.run_until_parked();
            assert_eq!(
                view.read_with(cx, |view, _| view.route),
                route,
                "keyboard activation should select {}",
                route.label()
            );
        }

        let reverse_routes = [
            CapriRoute::ComputerUse,
            CapriRoute::Agents,
            CapriRoute::Skills,
            CapriRoute::Tools,
            CapriRoute::Providers,
            CapriRoute::Conversations,
            CapriRoute::Home,
        ];
        for route in reverse_routes {
            cx.dispatch_keystroke(window_handle, Keystroke::parse("shift-tab").unwrap());
            cx.run_until_parked();

            let index = CapriRootView::route_index(route);
            let expected_focus = view.read_with(cx, |view, _| view.navigation_focus[index].clone());
            view.update_in(cx, |_, window, _| {
                assert!(
                    expected_focus.is_focused(window),
                    "Shift+Tab should focus the {} navigation item",
                    route.label()
                );
            });
        }
    }

    fn assert_shell_regions_do_not_overlap(cx: &mut VisualTestContext) {
        let navigation = cx
            .debug_bounds("primary-navigation")
            .expect("primary navigation bounds should be recorded");
        let content = cx
            .debug_bounds("main-content")
            .expect("main content bounds should be recorded");
        let context = cx
            .debug_bounds("context-panel")
            .expect("context panel bounds should be recorded");

        assert!(navigation.size.width > px(0.0));
        assert!(content.size.width > px(0.0));
        assert!(context.size.width > px(0.0));
        assert!(
            navigation.origin.x + navigation.size.width <= content.origin.x + px(1.0),
            "navigation overlaps main content"
        );
        assert!(
            content.origin.x + content.size.width <= context.origin.x + px(1.0),
            "main content overlaps context panel"
        );
    }

    #[gpui::test]
    fn shell_layout_reflows_at_minimum_large_and_scaled_sizes(cx: &mut TestAppContext) {
        let (_view, cx) = cx.add_window_view(|window, cx| {
            CapriRootView::new(ApplicationRuntime::start(), window, cx)
        });

        cx.simulate_resize(size(
            px(design_tokens::WINDOW_MIN_WIDTH),
            px(design_tokens::WINDOW_MIN_HEIGHT),
        ));
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let minimum_bounds = cx.update(|window, _| window.bounds());
        assert_eq!(
            minimum_bounds.size.width,
            px(design_tokens::WINDOW_MIN_WIDTH)
        );
        assert_eq!(
            minimum_bounds.size.height,
            px(design_tokens::WINDOW_MIN_HEIGHT)
        );
        assert_shell_regions_do_not_overlap(cx);

        cx.simulate_scale_factor_change(1.5);
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let scale_factor = cx.update(|window, _| window.scale_factor());
        assert!(
            (scale_factor - 1.5).abs() < 0.01,
            "expected scale factor 1.5, got {scale_factor}"
        );
        assert_shell_regions_do_not_overlap(cx);

        cx.simulate_resize(size(px(1440.0), px(900.0)));
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let large_bounds = cx.update(|window, _| window.bounds());
        assert_eq!(large_bounds.size.width, px(1440.0));
        assert_eq!(large_bounds.size.height, px(900.0));
        assert_shell_regions_do_not_overlap(cx);
    }
}
