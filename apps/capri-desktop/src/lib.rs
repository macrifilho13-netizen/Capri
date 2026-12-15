//! Shell da aplicação desktop Capri.
//!
//! Esta camada compõe navegação e apresenta estado de interface. Não executa
//! I/O, não chama adapters e não concede permissões de domínio.

use capri_application::ApplicationRuntime;
use gpui::prelude::*;
use gpui::{
    App, Context, Div, FocusHandle, KeyBinding, QuitMode, Render, TitlebarOptions, Window,
    WindowOptions, div, px, rgb,
};

gpui::actions!(
    capri_shell,
    [FocusNext, FocusPrevious, ActivateFocusedRoute]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppRoute {
    Overview,
    Conversations,
    Providers,
    Tools,
    Skills,
    Agents,
    ComputerUse,
    Operations,
}

impl AppRoute {
    const ALL: [Self; 8] = [
        Self::Overview,
        Self::Conversations,
        Self::Providers,
        Self::Tools,
        Self::Skills,
        Self::Agents,
        Self::ComputerUse,
        Self::Operations,
    ];

    const fn index(self) -> usize {
        match self {
            Self::Overview => 0,
            Self::Conversations => 1,
            Self::Providers => 2,
            Self::Tools => 3,
            Self::Skills => 4,
            Self::Agents => 5,
            Self::ComputerUse => 6,
            Self::Operations => 7,
        }
    }

    const fn id(self) -> &'static str {
        match self {
            Self::Overview => "navigation-overview",
            Self::Conversations => "navigation-conversations",
            Self::Providers => "navigation-providers",
            Self::Tools => "navigation-tools",
            Self::Skills => "navigation-skills",
            Self::Agents => "navigation-agents",
            Self::ComputerUse => "navigation-computer-use",
            Self::Operations => "navigation-operations",
        }
    }

    const fn code(self) -> &'static str {
        match self {
            Self::Overview => "OV",
            Self::Conversations => "CV",
            Self::Providers => "PV",
            Self::Tools => "TL",
            Self::Skills => "SK",
            Self::Agents => "AG",
            Self::ComputerUse => "CU",
            Self::Operations => "OP",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Visão geral",
            Self::Conversations => "Conversas",
            Self::Providers => "Provedores",
            Self::Tools => "Ferramentas",
            Self::Skills => "Skills",
            Self::Agents => "Agentes",
            Self::ComputerUse => "Computer Use",
            Self::Operations => "Painel operacional",
        }
    }

    const fn owner_mission(self) -> Option<&'static str> {
        match self {
            Self::Overview => None,
            Self::Conversations => Some("M0008"),
            Self::Providers => Some("M0007"),
            Self::Tools => Some("M0009"),
            Self::Skills => Some("M0010"),
            Self::Agents => Some("M0011"),
            Self::ComputerUse => Some("M0013/M0014"),
            Self::Operations => Some("M0015"),
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Overview => "Um ponto de partida claro para trabalhar com a Capri.",
            Self::Conversations => "Conversas, contexto e histórico local em um único espaço.",
            Self::Providers => "Configure e acompanhe os provedores de modelos suportados.",
            Self::Tools => {
                "Inspecione ferramentas, contratos e permissões antes de qualquer execução."
            }
            Self::Skills => "Organize Skills com origem, manifesto e capacidades explícitas.",
            Self::Agents => "Acompanhe tarefas e delegações com limites definidos.",
            Self::ComputerUse => {
                "Observe e, quando autorizado, interaja com o desktop de forma controlada."
            }
            Self::Operations => "Acompanhe o estado operacional e os diagnósticos da aplicação.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageState {
    Empty,
    Loading,
    Error,
}

impl PageState {
    const fn copy(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Empty => (
                "AINDA SEM CONTEÚDO",
                "Esta área ainda não possui informações.",
                "A capacidade será habilitada na missão correspondente. Nenhum serviço foi conectado nesta etapa.",
            ),
            Self::Loading => (
                "CARREGANDO",
                "Estamos buscando as informações.",
                "O estado de carregamento só deve aparecer enquanto uma consulta real estiver em andamento.",
            ),
            Self::Error => (
                "NÃO FOI POSSÍVEL CARREGAR",
                "Esta área não pôde ser atualizada.",
                "Verifique a operação e tente novamente somente quando houver uma ação segura de recuperação disponível.",
            ),
        }
    }
}

/// View raiz que mantém apenas o estado de navegação da apresentação.
pub struct CapriRootView {
    runtime: ApplicationRuntime,
    active_route: AppRoute,
    navigation_focus: [FocusHandle; 8],
}

impl CapriRootView {
    /// Cria a view e prepara a ordem de foco dos itens de navegação.
    pub fn new(runtime: ApplicationRuntime, cx: &mut Context<Self>) -> Self {
        Self {
            runtime,
            active_route: AppRoute::Overview,
            navigation_focus: std::array::from_fn(|index| {
                cx.focus_handle()
                    .tab_index(index as isize + 1)
                    .tab_stop(true)
            }),
        }
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }

    fn product_version(&self) -> &'static str {
        self.runtime.identity().version()
    }

    fn select_route(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        self.active_route = route;
        cx.notify();
    }

    fn activate_focused_route(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(route) = AppRoute::ALL
            .iter()
            .copied()
            .find(|route| self.navigation_focus[route.index()].is_focused(window))
        {
            self.select_route(route, cx);
        }
    }

    fn nav_item(&self, route: AppRoute, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.active_route == route;
        let background = if selected { 0x25394A } else { 0x121A24 };
        let foreground = if selected { 0xEDF2F7 } else { 0xA9B5C3 };
        let marker = if selected { 0x55C4B0 } else { 0x344252 };

        div()
            .id(route.id())
            .track_focus(&self.navigation_focus[route.index()])
            .tab_stop(true)
            .focus_visible(|style| style.bg(rgb(0x34485A)))
            .aria_label(route.label())
            .aria_selected(selected)
            .on_click(cx.listener(move |view, _event, _window, cx| {
                view.select_route(route, cx);
            }))
            .flex()
            .items_center()
            .gap_3()
            .w_full()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(rgb(background))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.))
                    .h(px(28.))
                    .rounded_md()
                    .bg(rgb(marker))
                    .text_size(px(10.))
                    .text_color(rgb(if selected { 0x0C1118 } else { 0xC4CFDA }))
                    .child(route.code()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(foreground))
                            .child(route.label()),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(0x7F91A4))
                            .child(route.owner_mission().unwrap_or("Área principal")),
                    ),
            )
    }

    fn nav_group(&self, title: &'static str, routes: &[AppRoute], cx: &mut Context<Self>) -> Div {
        let mut group = div().flex().flex_col().gap_1().child(
            div()
                .px_3()
                .py_2()
                .text_size(px(10.))
                .text_color(rgb(0x738397))
                .child(title),
        );

        for route in routes {
            group = group.child(self.nav_item(*route, cx));
        }

        group
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let workspace = [AppRoute::Overview, AppRoute::Conversations];
        let integrations = [AppRoute::Providers];
        let capabilities = [
            AppRoute::Tools,
            AppRoute::Skills,
            AppRoute::Agents,
            AppRoute::ComputerUse,
        ];
        let system = [AppRoute::Operations];

        div()
            .flex()
            .flex_col()
            .w(px(252.))
            .h_full()
            .p_4()
            .gap_4()
            .bg(rgb(0x121A24))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_2()
                    .py_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(38.))
                            .h(px(38.))
                            .rounded_lg()
                            .bg(rgb(0x55C4B0))
                            .text_size(px(19.))
                            .text_color(rgb(0x0C1118))
                            .child("C"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .text_color(rgb(0xEDF2F7))
                                    .child(self.product_name()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .text_color(rgb(0x7F91A4))
                                    .child("DESKTOP WORKSPACE"),
                            ),
                    ),
            )
            .child(div().h(px(1.)).w_full().bg(rgb(0x263342)))
            .child(self.nav_group("WORKSPACE", &workspace, cx))
            .child(self.nav_group("INTEGRAÇÕES", &integrations, cx))
            .child(self.nav_group("CAPACIDADES", &capabilities, cx))
            .child(self.nav_group("SISTEMA", &system, cx))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(0x182330))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(0xDCE5ED))
                            .child("AMBIENTE LOCAL"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(0x91A0B1))
                            .child("Integrações externas permanecem desligadas."),
                    ),
            )
            .child(
                div()
                    .px_2()
                    .text_size(px(10.))
                    .text_color(rgb(0x6F8092))
                    .child(format!("Capri {} · Preview", self.product_version())),
            )
    }

    fn top_bar(&self) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px_8()
            .py_4()
            .bg(rgb(0x0F151E))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(0x74869A))
                            .child("CAPRI  /  WORKSPACE"),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(0xE8EEF4))
                            .child(self.active_route.label()),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(0x182A2E))
                    .text_size(px(10.))
                    .text_color(rgb(0x79D5C3))
                    .child("LOCAL · SEM CONEXÕES"),
            )
    }

    fn page_heading(eyebrow: &'static str, title: &'static str, description: &'static str) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(0x70BEB3))
                    .child(eyebrow),
            )
            .child(
                div()
                    .text_size(px(29.))
                    .text_color(rgb(0xEDF2F7))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(0xA0ADBB))
                    .child(description),
            )
    }

    fn info_card(
        eyebrow: &'static str,
        title: &'static str,
        description: &'static str,
        accent: u32,
    ) -> Div {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .rounded_lg()
            .bg(rgb(0x182330))
            .child(div().w(px(28.)).h(px(3.)).rounded_lg().bg(rgb(accent)))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(0x8191A2))
                    .child(eyebrow),
            )
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(rgb(0xE6EDF4))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(0x9BA9B8))
                    .child(description),
            )
    }

    fn render_feedback(state: PageState) -> Div {
        let (label, title, description) = state.copy();
        let (background, accent) = match state {
            PageState::Empty => (0x182330, 0x8EA5BC),
            PageState::Loading => (0x1D2C36, 0x70BEB3),
            PageState::Error => (0x342326, 0xD97777),
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .rounded_lg()
            .bg(rgb(background))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(accent))
                    .child(label),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .text_color(rgb(0xE8EEF4))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(0xA7B4C1))
                    .child(description),
            )
    }

    fn render_content(&self) -> Div {
        let mut page = div().flex().flex_col().gap_6();

        if self.active_route == AppRoute::Overview {
            page = page
                .child(Self::page_heading(
                    "SEU ESPAÇO DE TRABALHO",
                    "IA com clareza e controle.",
                    "Uma interface local para organizar capacidades, acompanhar operações e manter você no comando.",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_5()
                        .rounded_lg()
                        .bg(rgb(0x1A2B32))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(0x75CBBB))
                                .child("FUNDAÇÃO DO DESKTOP"),
                        )
                        .child(
                            div()
                                .text_size(px(15.))
                                .text_color(rgb(0xEDF2F7))
                                .child("A estrutura principal da Capri está sendo construída."),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(0xA6B7C2))
                                .child("As áreas futuras aparecem na navegação, mas continuam indisponíveis até suas missões implementarem e validarem cada capacidade."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .child(Self::info_card(
                            "APLICAÇÃO",
                            "Shell desktop",
                            "Navegação e composição visual em desenvolvimento na M0006.",
                            0x55C4B0,
                        ))
                        .child(Self::info_card(
                            "INTEGRAÇÕES",
                            "Desligadas",
                            "Nenhum provedor ou serviço externo foi conectado.",
                            0xD9A85E,
                        ))
                        .child(Self::info_card(
                            "AUTORIZAÇÕES",
                            "Sem ações",
                            "Nenhuma ferramenta ou ação externa está habilitada nesta etapa.",
                            0x8FA5C1,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(0xD7E0E9))
                                .child("PRÓXIMAS ÁREAS"),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(0x8F9EAD))
                                .child("Provedores, conversas, ferramentas e automações serão liberados por missões independentes, com validações próprias."),
                        ),
                );
        } else {
            let mission = self.active_route.owner_mission().unwrap_or("M0006");
            page = page
                .child(Self::page_heading(
                    "ÁREA PLANEJADA",
                    self.active_route.label(),
                    self.active_route.description(),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_4()
                        .rounded_lg()
                        .bg(rgb(0x182A2E))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(0x75CBBB))
                                .child(format!("RESPONSABILIDADE: {mission}")),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(0xB3C1CD))
                                .child("Esta rota faz parte da estrutura de navegação, mas ainda não representa uma funcionalidade disponível."),
                        ),
                )
                .child(Self::render_feedback(PageState::Empty));
        }

        page
    }
}

impl Render for CapriRootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .bg(rgb(0x0C1118))
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|view, _: &ActivateFocusedRoute, window, cx| {
                view.activate_focused_route(window, cx);
            }))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .child(self.top_bar())
                    .child(div().flex_1().p_8().child(self.render_content())),
            )
    }
}

/// Inicializa o runtime e executa o ciclo de vida da aplicação GPUI.
pub fn run() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
            ]);

            let runtime = ApplicationRuntime::start();
            let window_options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Capri".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(window_options, move |window, cx| {
                cx.new(|cx| {
                    let view = CapriRootView::new(runtime, cx);
                    window.focus(&view.navigation_focus[0], cx);
                    view
                })
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestApp;
    use std::collections::HashSet;

    #[test]
    fn route_catalog_has_unique_stable_ids() {
        let mut ids = HashSet::new();
        for route in AppRoute::ALL {
            assert!(ids.insert(route.id()));
            assert!(!route.label().is_empty());
        }
        assert_eq!(AppRoute::ALL.len(), 8);
    }

    #[test]
    fn future_routes_are_assigned_to_a_mission() {
        for route in AppRoute::ALL {
            if route != AppRoute::Overview {
                assert!(route.owner_mission().is_some());
            }
        }
    }

    #[test]
    fn page_states_have_distinct_user_guidance() {
        let empty = PageState::Empty.copy();
        let loading = PageState::Loading.copy();
        let error = PageState::Error.copy();

        assert_ne!(empty.0, loading.0);
        assert_ne!(loading.0, error.0);
        assert_ne!(empty.1, error.1);
        assert!(!empty.2.is_empty());
        assert!(!loading.2.is_empty());
        assert!(!error.2.is_empty());
    }

    #[test]
    fn gpui_can_create_the_capri_shell_root_view() {
        let mut app = TestApp::new();
        let window = app.open_window(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        assert_eq!(window.read(|view, _| view.product_name()), "Capri");
        assert_eq!(window.read(|view, _| view.product_version()), "0.1.0");
    }

    #[test]
    fn keyboard_navigation_moves_focus_and_activates_routes() {
        let mut app = TestApp::new();
        app.update(|cx| {
            cx.bind_keys([
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
            ]);
        });

        let mut window = app.open_window(|window, cx| {
            let view = CapriRootView::new(ApplicationRuntime::start(), cx);
            window.focus(&view.navigation_focus[0], cx);
            view
        });

        window.simulate_keystrokes("tab enter");
        assert_eq!(
            window.read(|view, _| view.active_route),
            AppRoute::Conversations
        );

        window.simulate_keystrokes("shift-tab space");
        assert_eq!(window.read(|view, _| view.active_route), AppRoute::Overview);
    }
}
