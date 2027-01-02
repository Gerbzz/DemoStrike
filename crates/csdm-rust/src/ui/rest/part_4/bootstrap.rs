//! Pure-Rust port of `src/ui/bootstrap/` (startup provider hierarchy, database connection flow,
//! initial route redirection, drop zone, locale loader, navigation listener, and WebSocket listeners).

use serde::{Deserialize, Serialize};

use super::types::{
    element_ids, get_locale_folder_name, renderer_client_messages, route_path,
    server_push_messages, shared_server_messages, AppSettings, ArgumentName, ComponentDescriptor,
    DatabaseMode, DatabaseSettings, ErrorCode, Game, Page, Platform, RestPart4Error, StartPath,
    StartupArgument, Status, ToastDescriptor, ToastType, VideoSettings,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/database-status.ts
/// Database connection lifecycle state matching `DatabaseStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseStatus {
    #[default]
    Idle,
    Connected,
    Disconnected,
    Error,
}

/// Structured error returned by the server's `connect-database` handler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectDatabaseError {
    pub code: ErrorCode,
    pub message: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/bootstrap-actions.ts
/// Redux actions for the bootstrap slice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum BootstrapAction {
    #[serde(rename = "bootstrap/initializationSuccess")]
    InitializeAppSuccess {
        /// Opaque initialization payload consumed by sibling slices (maps, cameras, etc.).
        payload: serde_json::Value,
    },
    #[serde(rename = "bootstrap/connectDatabaseSuccess")]
    ConnectDatabaseSuccess,
    #[serde(rename = "bootstrap/connectDatabaseError")]
    ConnectDatabaseError { error: Option<ConnectDatabaseError> },
    #[serde(rename = "bootstrap/disconnectDatabaseSuccess")]
    DisconnectDatabaseSuccess,
}

impl BootstrapAction {
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::InitializeAppSuccess { .. } => "bootstrap/initializationSuccess",
            Self::ConnectDatabaseSuccess => "bootstrap/connectDatabaseSuccess",
            Self::ConnectDatabaseError { .. } => "bootstrap/connectDatabaseError",
            Self::DisconnectDatabaseSuccess => "bootstrap/disconnectDatabaseSuccess",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/bootstrap-reducer.ts
/// State managed by `bootstrapReducer`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub database_status: DatabaseStatus,
    pub error: Option<ConnectDatabaseError>,
}

/// Pure reducer matching upstream `bootstrapReducer`.
pub fn bootstrap_reducer(mut state: BootstrapState, action: BootstrapAction) -> BootstrapState {
    match action {
        BootstrapAction::ConnectDatabaseSuccess => {
            state.database_status = DatabaseStatus::Connected;
            state.error = None;
        }
        BootstrapAction::ConnectDatabaseError { error } => {
            state.database_status = DatabaseStatus::Error;
            state.error = error;
        }
        BootstrapAction::DisconnectDatabaseSuccess => {
            state.database_status = DatabaseStatus::Disconnected;
            state.error = None;
        }
        BootstrapAction::InitializeAppSuccess { .. } => {}
    }
    state
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-bootstrap-state.ts
/// Selector returning the bootstrap slice.
pub fn use_bootstrap_state(state: &BootstrapState) -> &BootstrapState {
    state
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-database-status.ts
/// Selector returning the current [`DatabaseStatus`].
pub fn use_database_status(state: &BootstrapState) -> DatabaseStatus {
    use_bootstrap_state(state).database_status
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-content.tsx
/// Descriptor for `<AppContent>` flex main viewport container.
pub fn describe_app_content(children: Vec<ComponentDescriptor>) -> ComponentDescriptor {
    ComponentDescriptor::new("AppContent")
        .with_class("flex w-full flex-1 flex-col overflow-hidden bg-gray-50")
        .with_children(children)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-wrapper.tsx
/// Descriptor for `<AppWrapper>` outer height-constrained shell container.
pub fn describe_app_wrapper(children: Vec<ComponentDescriptor>) -> ComponentDescriptor {
    ComponentDescriptor::new("AppWrapper")
        .with_class("flex h-[calc(100vh-var(--title-bar-height))] overflow-hidden")
        .with_children(children)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/loading.tsx
/// Descriptor for `<Loading>` centered spinner view.
pub fn describe_loading() -> ComponentDescriptor {
    ComponentDescriptor::new("Loading")
        .with_class("flex h-full items-center justify-center")
        .with_children(vec![ComponentDescriptor::new("Spinner").with_props(
            serde_json::json!({ "size": 70 }),
        )])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/loading-error.tsx
/// Descriptor for `<LoadingError>` fatal bootstrap error screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadingErrorProps {
    pub title: String,
    pub error: String,
}

pub fn describe_loading_error(props: &LoadingErrorProps) -> ComponentDescriptor {
    ComponentDescriptor::new("LoadingError")
        .with_class("flex h-screen flex-col items-center justify-center")
        .with_props(serde_json::json!({
            "title": props.title,
            "error": props.error,
        }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/arguments-provider.tsx
/// State held by `ArgumentsProvider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArgumentsState {
    pub status: Status,
    pub arguments: Vec<StartupArgument>,
    pub cleared_in_host: bool,
}

impl Default for ArgumentsState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            arguments: Vec::new(),
            cleared_in_host: false,
        }
    }
}

impl ArgumentsState {
    pub fn load_success(&mut self, args: Vec<StartupArgument>) {
        self.arguments = args;
        self.status = Status::Success;
    }

    pub fn clear_arguments(&mut self) {
        self.cleared_in_host = true;
        self.arguments.clear();
    }

    pub fn view(&self) -> ComponentDescriptor {
        match self.status {
            Status::Loading | Status::Idle => describe_loading(),
            Status::Success | Status::Error => {
                ComponentDescriptor::new("ArgumentsProvider").with_props(serde_json::json!({
                    "argumentCount": self.arguments.len(),
                }))
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-arguments-context.ts
/// Returns the active [`ArgumentsState`] context or an error if missing.
pub fn use_arguments_context(
    context: Option<&ArgumentsState>,
) -> Result<&ArgumentsState, RestPart4Error> {
    context.ok_or(RestPart4Error::MissingArgumentsContext)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-argument.ts
/// Finds a startup argument value by [`ArgumentName`].
pub fn use_argument<'a>(context: &'a ArgumentsState, name: ArgumentName) -> Option<&'a str> {
    context
        .arguments
        .iter()
        .find(|arg| arg.name == name)
        .map(|arg| arg.value.as_str())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/connect-database/help-link.tsx
/// Builds the platform-specific external PostgreSQL setup guide URL.
pub fn get_documentation_link(platform: Platform) -> String {
    format!(
        "https://cs-demo-manager.com/docs/installation?os={}#using-an-external-postgresql-server",
        platform.docs_os_param()
    )
}

/// Descriptor for `<HelpLink>` inside `<ConnectDatabase>`.
pub fn describe_help_link(platform: Platform) -> ComponentDescriptor {
    ComponentDescriptor::new("HelpLink").with_props(serde_json::json!({
        "href": get_documentation_link(platform),
        "label": "Please read the documentation for help.",
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/connect-database/connect-database.tsx
/// Auto-retry delay when the app is launched automatically at OS login (10 seconds).
pub const LOGIN_AUTO_RETRY_DELAY_MS: u64 = 10_000;

/// Migration guide URL shown on embedded PostgreSQL version mismatch.
pub const EMBEDDED_DB_MIGRATION_GUIDE_URL: &str =
    "https://cs-demo-manager.com/docs/guides/database#upgrading-the-embedded-database";

/// Categorized error remediation view rendered by `ErrorHint`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorHintKind {
    DatabaseSchemaVersionMismatch,
    EmbeddedDatabaseBinariesNotFound,
    EmbeddedDatabaseVersionMismatch { migration_guide_url: String },
    EmbeddedDatabaseError { folder_path: String },
    ConnectionRefused,
    GenericPostgresCheck,
}

/// Mirrors `ErrorHint` switching in `connect-database.tsx`.
pub fn resolve_database_error_hint(
    error: &ConnectDatabaseError,
    embedded_database_folder_path: &str,
) -> ErrorHintKind {
    match error.code {
        ErrorCode::DatabaseSchemaVersionMismatch => ErrorHintKind::DatabaseSchemaVersionMismatch,
        ErrorCode::EmbeddedDatabaseBinariesNotFound => {
            ErrorHintKind::EmbeddedDatabaseBinariesNotFound
        }
        ErrorCode::EmbeddedDatabaseVersionMismatch => {
            ErrorHintKind::EmbeddedDatabaseVersionMismatch {
                migration_guide_url: EMBEDDED_DB_MIGRATION_GUIDE_URL.to_string(),
            }
        }
        ErrorCode::EmbeddedDatabaseInitializationFailed
        | ErrorCode::EmbeddedDatabaseStartFailed => ErrorHintKind::EmbeddedDatabaseError {
            folder_path: embedded_database_folder_path.to_string(),
        },
        _ if error.message.contains("ECONNREFUSED") => ErrorHintKind::ConnectionRefused,
        _ => ErrorHintKind::GenericPostgresCheck,
    }
}

/// Form and retry state model for `<ConnectDatabase>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectDatabaseState {
    pub settings: DatabaseSettings,
    pub is_connecting: bool,
    /// `-1` when not auto-retrying; otherwise rounded seconds remaining.
    pub seconds_before_next_try: i32,
    pub auto_retry_enabled: bool,
    pub error: Option<ConnectDatabaseError>,
}

impl ConnectDatabaseState {
    pub fn new(
        settings: DatabaseSettings,
        app_opened_at_login_arg: Option<&str>,
        error: Option<ConnectDatabaseError>,
    ) -> Self {
        Self {
            settings,
            is_connecting: false,
            seconds_before_next_try: -1,
            auto_retry_enabled: app_opened_at_login_arg == Some("true"),
            error,
        }
    }

    pub fn is_embedded(&self) -> bool {
        self.settings.mode == DatabaseMode::Embedded
    }

    pub fn submit_button_label(&self) -> &'static str {
        if self.is_embedded() {
            "Continue"
        } else {
            "Connect"
        }
    }

    pub fn stop_retrying(&mut self) {
        self.seconds_before_next_try = -1;
        self.auto_retry_enabled = false;
    }

    /// Advances the 10-second login auto-retry loop. Returns `true` when a retry should fire.
    pub fn tick_auto_retry(&mut self, elapsed_ms: u64) -> bool {
        if !self.auto_retry_enabled {
            return false;
        }
        if elapsed_ms >= LOGIN_AUTO_RETRY_DELAY_MS {
            true
        } else {
            let remaining = (LOGIN_AUTO_RETRY_DELAY_MS - elapsed_ms) as f64 / 1000.0;
            self.seconds_before_next_try = remaining.round() as i32;
            false
        }
    }

    /// Handles a database connection attempt result and returns the dispatched action.
    pub fn finish_attempt(&mut self, error: Option<ConnectDatabaseError>) -> BootstrapAction {
        match error {
            Some(err) => {
                self.is_connecting = false;
                self.error = Some(err.clone());
                BootstrapAction::ConnectDatabaseError { error: Some(err) }
            }
            None => {
                self.error = None;
                BootstrapAction::ConnectDatabaseSuccess
            }
        }
    }

    /// Handles key input (`Enter` triggers immediate reconnect).
    pub fn should_submit_on_key(key: &str) -> bool {
        key == "Enter"
    }

    /// Returns serializable UI descriptor matching `<ConnectDatabase>`.
    pub fn describe(&self, platform: Platform, embedded_folder: &str) -> ComponentDescriptor {
        let hint = self
            .error
            .as_ref()
            .map(|e| resolve_database_error_hint(e, embedded_folder));
        let inner = ComponentDescriptor::new("ConnectDatabase")
            .with_class("m-auto flex w-[560px] flex-col gap-y-16")
            .with_props(serde_json::json!({
                "mode": self.settings.mode,
                "isEmbedded": self.is_embedded(),
                "isConnecting": self.is_connecting,
                "submitLabel": self.submit_button_label(),
                "secondsBeforeNextTry": self.seconds_before_next_try,
                "errorHint": hint,
                "showExternalForm": !self.is_embedded(),
                "docsUrl": get_documentation_link(platform),
            }));
        describe_app_wrapper(vec![describe_app_content(vec![inner])])
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/database-loader.tsx
/// Resolves which view `<DatabaseLoader>` renders for a given [`DatabaseStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseLoaderView {
    Loading,
    ConnectDatabase,
    Children,
}

pub fn database_loader_view(status: DatabaseStatus) -> DatabaseLoaderView {
    match status {
        DatabaseStatus::Idle => DatabaseLoaderView::Loading,
        DatabaseStatus::Error | DatabaseStatus::Disconnected => DatabaseLoaderView::ConnectDatabase,
        DatabaseStatus::Connected => DatabaseLoaderView::Children,
    }
}

/// Returns `true` when `<DatabaseLoader>` should kick off automatic connection.
pub const fn should_auto_connect_database(status: DatabaseStatus) -> bool {
    matches!(status, DatabaseStatus::Idle)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app-loader.tsx
/// State machine for `<AppLoader>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLoaderState {
    pub status: Status,
    pub error: String,
    pub message_name: String,
}

impl Default for AppLoaderState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            error: String::new(),
            message_name: renderer_client_messages::INITIALIZE_APPLICATION.to_string(),
        }
    }
}

impl AppLoaderState {
    pub fn on_success(&mut self, payload: serde_json::Value) -> BootstrapAction {
        self.status = Status::Success;
        self.error.clear();
        BootstrapAction::InitializeAppSuccess { payload }
    }

    pub fn on_error(&mut self, error: Option<&str>) {
        self.status = Status::Error;
        self.error = error
            .filter(|s| !s.is_empty())
            .unwrap_or("An error occurred while loading the application.")
            .to_string();
    }

    pub fn describe(&self) -> ComponentDescriptor {
        match self.status {
            Status::Loading | Status::Idle => describe_loading(),
            Status::Error => describe_loading_error(&LoadingErrorProps {
                title: "An error occurred while loading the application.".to_string(),
                error: self.error.clone(),
            }),
            Status::Success => ComponentDescriptor::new("App"),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/app.tsx
/// Startup side effects executed once `<App>` mounts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStartupEffects {
    pub cleared_arguments: bool,
    pub show_changelog_dialog: bool,
    pub root_descriptor: ComponentDescriptor,
}

pub fn run_app_mount_effects(
    arguments: &mut ArgumentsState,
    should_show_changelog: bool,
) -> AppStartupEffects {
    arguments.clear_arguments();
    let root_descriptor = ComponentDescriptor::new("NavigationListener").with_children(vec![
        ComponentDescriptor::new("DropZone").with_children(vec![ComponentDescriptor::new(
            "ContextMenuProvider",
        )
        .with_children(vec![describe_app_wrapper(vec![
            ComponentDescriptor::new("LeftBar"),
            ComponentDescriptor::new("ViewTransition")
                .with_props(serde_json::json!({ "default": "page" }))
                .with_children(vec![describe_app_content(vec![ComponentDescriptor::new(
                    "Outlet",
                )])]),
        ])])]),
    ]);
    AppStartupEffects {
        cleared_arguments: arguments.cleared_in_host,
        show_changelog_dialog: should_show_changelog,
        root_descriptor,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/drop-zone.tsx
/// Returns the first dropped file path ending in `.dem`, mirroring `DropZone.onDrop`.
pub fn first_dropped_demo_path<'a>(paths: &'a [impl AsRef<str>]) -> Option<&'a str> {
    for path in paths {
        let s = path.as_ref();
        if s.ends_with(".dem") {
            return Some(s);
        }
    }
    None
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/initial-route-redirector.tsx
/// Resolved initial navigation decision mirroring `InitialRouteRedirector`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialRouteDecision {
    pub open_settings: bool,
    pub route: String,
    pub replace: bool,
}

/// Computes the initial route from optional `start-path` CLI arg and user `initialPage`.
pub fn resolve_initial_route(
    start_path_argument: Option<&str>,
    default_page: Page,
) -> InitialRouteDecision {
    let parsed_arg = start_path_argument.and_then(StartPath::parse);
    let open_settings = parsed_arg == Some(StartPath::Settings);

    let route = match parsed_arg {
        Some(StartPath::Bans) => route_path::BAN.to_string(),
        Some(StartPath::Demos) => route_path::DEMOS.to_string(),
        Some(StartPath::Downloads) => route_path::build_pending_download_path(),
        Some(StartPath::Matches) => route_path::MATCHES.to_string(),
        Some(StartPath::Players) => route_path::PLAYERS.to_string(),
        Some(StartPath::Search) => route_path::SEARCH.to_string(),
        Some(StartPath::Teams) => route_path::TEAMS.to_string(),
        Some(StartPath::Settings) | None => match default_page {
            Page::Demos => route_path::DEMOS.to_string(),
            Page::Download => route_path::DOWNLOADS.to_string(),
            Page::Players => route_path::PLAYERS.to_string(),
            Page::Teams => route_path::TEAMS.to_string(),
            Page::Matches => route_path::MATCHES.to_string(),
        },
    };

    InitialRouteDecision {
        open_settings,
        route,
        replace: true,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/locale-provider.tsx
/// State representing loaded translation catalog in `<LocaleProvider>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocaleProviderState {
    pub active_locale: String,
    pub catalog_path: String,
    pub fell_back_to_english: bool,
}

impl LocaleProviderState {
    /// Resolves translation catalog path with fallback to English on load failure.
    pub fn load(locale: &str, available_folders: &[&str]) -> Self {
        let folder = get_locale_folder_name(locale);
        if available_folders.contains(&folder.as_str()) {
            Self {
                active_locale: locale.to_string(),
                catalog_path: format!("../translations/{folder}/messages.po"),
                fell_back_to_english: false,
            }
        } else {
            Self {
                active_locale: "en".to_string(),
                catalog_path: "../translations/en/messages.po".to_string(),
                fell_back_to_english: true,
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/navigation-listener.tsx
/// Channels subscribed by `<NavigationListener>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationListenerConfig {
    pub ipc_channels: Vec<String>,
    pub ws_channels: Vec<String>,
    pub initial_demo_path_argument: Option<String>,
}

impl NavigationListenerConfig {
    pub fn new(demo_path_argument: Option<String>) -> Self {
        Self {
            ipc_channels: vec![
                "onNavigateToBans".to_string(),
                "onNavigateToPendingDownloads".to_string(),
                "onOpenDemoFile".to_string(),
            ],
            ws_channels: vec![
                server_push_messages::ADD_VIDEO_SEQUENCE.to_string(),
                server_push_messages::NAVIGATE_TO_DEMO.to_string(),
                server_push_messages::NAVIGATE_TO_MATCH.to_string(),
            ],
            initial_demo_path_argument: demo_path_argument,
        }
    }

    pub fn initial_outgoing_message(&self) -> Option<(String, String)> {
        self.initial_demo_path_argument.as_ref().map(|path| {
            (
                renderer_client_messages::NAVIGATE_TO_DEMO_OR_MATCH.to_string(),
                path.clone(),
            )
        })
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/root.tsx
/// Canonical provider nesting order for `<Root>`.
pub const ROOT_PROVIDER_CHAIN: &[&str] = &[
    "ReduxProvider",
    "MotionConfig",
    "LocaleProvider",
    "TitleBar",
    "ArgumentsProvider",
    "ToastsProvider",
    "SettingsProvider",
    "WebSocketProvider",
    "DialogProvider",
    "DatabaseLoader",
    "SettingsOverlayProvider",
    "AppLoader",
];

/// Builds the full `<Root>` component descriptor tree (optionally wrapped in `StrictMode`).
pub fn describe_root(strict_mode_enabled: bool) -> ComponentDescriptor {
    let app_element = ComponentDescriptor::new("div")
        .with_id(element_ids::APP_ELEMENT_ID)
        .with_class("h-[calc(100vh-var(--title-bar-height))]")
        .with_children(vec![ComponentDescriptor::new("ArgumentsProvider")
            .with_children(vec![ComponentDescriptor::new("ToastsProvider")
                .with_children(vec![ComponentDescriptor::new("SettingsProvider")
                    .with_children(vec![ComponentDescriptor::new("WebSocketProvider")
                        .with_children(vec![ComponentDescriptor::new("DialogProvider")
                            .with_props(serde_json::json!({
                                "inertElementId": element_ids::APP_ELEMENT_ID
                            }))
                            .with_children(vec![ComponentDescriptor::new("DatabaseLoader")
                                .with_children(vec![ComponentDescriptor::new(
                                    "SettingsOverlayProvider",
                                )
                                .with_children(vec![ComponentDescriptor::new(
                                    "AppLoader",
                                )])])])])])])])]);

    let app = ComponentDescriptor::new("ReduxProvider").with_children(vec![
        ComponentDescriptor::new("MotionConfig")
            .with_props(serde_json::json!({ "reducedMotion": "user" }))
            .with_children(vec![ComponentDescriptor::new("LocaleProvider")
                .with_children(vec![ComponentDescriptor::new("TitleBar"), app_element])]),
    ]);

    if strict_mode_enabled {
        ComponentDescriptor::new("StrictMode").with_children(vec![app])
    } else {
        app
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/settings-provider.tsx
/// State machine for `<SettingsProvider>`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsProviderState {
    pub status: Status,
    pub settings: Option<AppSettings>,
    pub error: String,
}

impl SettingsProviderState {
    pub fn loading() -> Self {
        Self {
            status: Status::Loading,
            settings: None,
            error: String::new(),
        }
    }

    pub fn on_loaded(&mut self, settings: AppSettings) -> DispatchedEffect {
        self.status = Status::Success;
        self.error.clear();
        self.settings = Some(settings.clone());
        DispatchedEffect::Dispatch {
            action_type: "settings/updated".to_string(),
            payload: serde_json::json!({ "settings": settings }),
        }
    }

    pub fn on_error(&mut self, error_message: impl Into<String>) {
        self.status = Status::Error;
        self.error = error_message.into();
    }

    pub fn describe(&self) -> ComponentDescriptor {
        match self.status {
            Status::Loading | Status::Idle => describe_loading(),
            Status::Error => describe_loading_error(&LoadingErrorProps {
                title: "An error occurred while loading settings.".to_string(),
                error: self.error.clone(),
            }),
            Status::Success => ComponentDescriptor::new("SettingsProviderChildren"),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-provider.tsx
/// Formats the local WebSocket failure message matching `WebSocketProvider`.
pub fn format_web_socket_connection_error(port: u16, code: u16) -> String {
    format!(
        "The connection to the local server on port {port} failed with code {code}. The port might be reserved or blocked by another application. Restarting your computer or freeing the port may fix the issue."
    )
}

/// State machine for `<WebSocketProvider>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSocketProviderState {
    pub status: Status,
    pub error: String,
    pub registered_listeners: Vec<String>,
}

impl Default for WebSocketProviderState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            error: String::new(),
            registered_listeners: all_registered_web_socket_event_names()
                .into_iter()
                .map(str::to_string)
                .collect(),
        }
    }
}

impl WebSocketProviderState {
    pub fn on_connection_success(&mut self) {
        self.status = Status::Success;
        self.error.clear();
    }

    pub fn on_connection_error(&mut self, port: u16, code: u16) {
        self.status = Status::Error;
        self.error = format_web_socket_connection_error(port, code);
    }

    pub fn describe(&self) -> ComponentDescriptor {
        match self.status {
            Status::Loading | Status::Idle => describe_loading(),
            Status::Error => describe_loading_error(&LoadingErrorProps {
                title: "An error occurred connecting to the WebSocket server.".to_string(),
                error: self.error.clone(),
            }),
            Status::Success => ComponentDescriptor::new("WebSocketContext.Provider")
                .with_props(serde_json::json!({
                    "listenerCount": self.registered_listeners.len(),
                })),
        }
    }
}

/// Side effect emitted when a WebSocket push message is handled by bootstrap listeners.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchedEffect {
    Dispatch {
        action_type: String,
        payload: serde_json::Value,
    },
    ShowToast(ToastDescriptor),
    Navigate {
        path: String,
    },
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-analyses-listeners.ts
pub const ANALYSES_LISTENER_EVENTS: &[&str] = &[
    server_push_messages::DEMOS_ADDED_TO_ANALYSES,
    server_push_messages::DEMOS_REMOVED_FROM_ANALYSES,
    server_push_messages::ANALYSIS_UPDATED,
    server_push_messages::MATCH_INSERTED,
];

/// Handles an analyses push message and returns the dispatched Redux effect.
pub fn handle_analyses_event(
    event_name: &str,
    payload: serde_json::Value,
) -> Option<DispatchedEffect> {
    let action_type = match event_name {
        server_push_messages::DEMOS_ADDED_TO_ANALYSES => "analyses/demosAdded",
        server_push_messages::DEMOS_REMOVED_FROM_ANALYSES => "analyses/demosRemoved",
        server_push_messages::ANALYSIS_UPDATED => "analyses/analysisUpdated",
        server_push_messages::MATCH_INSERTED => "analyses/insertMatchSuccess",
        _ => return None,
    };
    Some(DispatchedEffect::Dispatch {
        action_type: action_type.to_string(),
        payload,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-ban-listeners.tsx
pub const BAN_LISTENER_EVENTS: &[&str] = &[shared_server_messages::NEW_BANNED_ACCOUNTS_ERROR];

/// Maps Steam ban-check error codes to the exact upstream toast notification.
pub fn handle_ban_error_event(error_code: ErrorCode) -> DispatchedEffect {
    let content = match error_code {
        ErrorCode::SteamApiForbidden => "The Steam API returned a forbidden error".to_string(),
        ErrorCode::SteamApiTooManyRequests => "Steam API returned a 429 status code".to_string(),
        other => format!(
            "An error occurred while checking for new banned Steam accounts (code {})",
            other.code()
        ),
    };
    DispatchedEffect::ShowToast(ToastDescriptor {
        id: "check-new-banned-accounts-error".to_string(),
        content,
        toast_type: ToastType::Error,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-counter-strike-listeners.tsx
pub const COUNTER_STRIKE_LISTENER_EVENTS: &[&str] = &[
    server_push_messages::STARTING_COUNTER_STRIKE,
    server_push_messages::COUNTER_STRIKE_ERROR,
];

/// Handles `StartingCounterStrike` push event.
pub fn handle_counter_strike_starting() -> DispatchedEffect {
    DispatchedEffect::ShowToast(ToastDescriptor {
        id: "game-starting".to_string(),
        content: "Counter-Strike starting…".to_string(),
        toast_type: ToastType::Info,
    })
}

/// Handles `CounterStrikeError` push event with game-aware playback message.
pub fn handle_counter_strike_error(error_code: ErrorCode, game: Game) -> DispatchedEffect {
    let game_label = match game {
        Game::Csgo => "CS:GO",
        Game::Cs2 => "CS2",
        Game::Cs2Lt => "CS2 LT",
    };
    DispatchedEffect::ShowToast(ToastDescriptor {
        id: "game-starting".to_string(),
        content: format!(
            "Failed to start {game_label} playback (error code {})",
            error_code.code()
        ),
        toast_type: ToastType::Error,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-downloads-listeners.ts
pub const DOWNLOADS_LISTENER_EVENTS: &[&str] = &[
    server_push_messages::DOWNLOADS_ADDED,
    server_push_messages::DOWNLOAD_DEMO_PROGRESS,
    server_push_messages::DOWNLOAD_DEMO_EXPIRED,
    server_push_messages::DOWNLOAD_DEMO_SUCCESS,
    server_push_messages::DOWNLOAD_DEMO_CORRUPTED,
    server_push_messages::DOWNLOAD_DEMO_ERROR,
    server_push_messages::DOWNLOAD_DEMO_IN_CURRENT_FOLDER_LOADED,
    server_push_messages::FETCH_LAST_VALVE_MATCHES_START,
    server_push_messages::FETCH_LAST_VALVE_MATCHES_SUCCESS,
    server_push_messages::FETCH_LAST_VALVE_MATCHES_ERROR,
    server_push_messages::FETCH_LAST_VALVE_MATCHES_STEAM_ID_DETECTED,
];

/// Handles downloads and Valve last-matches push messages.
pub fn handle_downloads_event(
    event_name: &str,
    payload: serde_json::Value,
) -> Option<DispatchedEffect> {
    let action_type = match event_name {
        server_push_messages::DOWNLOADS_ADDED => "downloads/downloadsAdded",
        server_push_messages::DOWNLOAD_DEMO_PROGRESS => "downloads/downloadDemoProgressChanged",
        server_push_messages::DOWNLOAD_DEMO_EXPIRED => "downloads/downloadDemoExpired",
        server_push_messages::DOWNLOAD_DEMO_SUCCESS => "downloads/downloadDemoSuccess",
        server_push_messages::DOWNLOAD_DEMO_CORRUPTED => "downloads/downloadDemoCorrupted",
        server_push_messages::DOWNLOAD_DEMO_ERROR => "downloads/downloadDemoError",
        server_push_messages::DOWNLOAD_DEMO_IN_CURRENT_FOLDER_LOADED => {
            "downloads/demoDownloadedInCurrentFolderLoaded"
        }
        server_push_messages::FETCH_LAST_VALVE_MATCHES_START => "valve/fetchLastMatchesStart",
        server_push_messages::FETCH_LAST_VALVE_MATCHES_SUCCESS => "valve/fetchLastMatchesSuccess",
        server_push_messages::FETCH_LAST_VALVE_MATCHES_ERROR => "valve/fetchLastMatchesError",
        server_push_messages::FETCH_LAST_VALVE_MATCHES_STEAM_ID_DETECTED => {
            "valve/currentSteamIdDetected"
        }
        _ => return None,
    };
    Some(DispatchedEffect::Dispatch {
        action_type: action_type.to_string(),
        payload,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-game-video-sequence-listener.ts
/// Focused player captured when marking a video sequence from the CS2 plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusedPlayer {
    pub steam_id: String,
    pub name: String,
}

/// Payload for `ServerPushMessageName.AddVideoSequence`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVideoSequencePayload {
    pub demo_path: String,
    pub checksum: Option<String>,
    pub start_tick: i64,
    pub end_tick: i64,
    pub focused_player: Option<FocusedPlayer>,
}

/// Player camera focus entry generated inside a video sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraFocus {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
}

/// Video sequence model mirroring `csdm/common/types/sequence#Sequence`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    pub number: u32,
    pub start_tick: i64,
    pub end_tick: i64,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub death_notices_duration: f64,
    pub players_options: Vec<serde_json::Value>,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<serde_json::Value>,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
}

/// Computes the next sequence number (max existing + 1, or 1 when empty).
pub fn get_next_sequence_number(existing_numbers: &[u32]) -> u32 {
    existing_numbers.iter().copied().max().unwrap_or(0) + 1
}

/// Builds a [`Sequence`] and all resulting effects for an `AddVideoSequence` game push event.
pub fn handle_game_video_sequence_event(
    payload: &GameVideoSequencePayload,
    existing_sequence_numbers: &[u32],
    video_settings: &VideoSettings,
) -> (Sequence, Vec<DispatchedEffect>) {
    let player_cameras = match &payload.focused_player {
        None => Vec::new(),
        Some(player) => vec![PlayerCameraFocus {
            tick: payload.start_tick,
            player_steam_id: player.steam_id.clone(),
            player_name: player.name.clone(),
        }],
    };

    let sequence = Sequence {
        number: get_next_sequence_number(existing_sequence_numbers),
        start_tick: payload.start_tick,
        end_tick: payload.end_tick,
        show_x_ray: video_settings.show_x_ray,
        show_assists: video_settings.show_assists,
        show_only_death_notices: video_settings.show_only_death_notices,
        death_notices_duration: video_settings.death_notices_duration,
        players_options: Vec::new(),
        player_cameras,
        cameras: Vec::new(),
        player_voices_enabled: video_settings.player_voices_enabled,
        record_audio: video_settings.record_audio,
    };

    let mut effects = vec![DispatchedEffect::Dispatch {
        action_type: "sequences/addSequence".to_string(),
        payload: serde_json::json!({
            "demoFilePath": payload.demo_path,
            "sequence": sequence,
        }),
    }];

    match &payload.checksum {
        None => {
            effects.push(DispatchedEffect::ShowToast(ToastDescriptor {
                id: "game-video-sequence".to_string(),
                content: "Sequence added, analyze the demo to see it in the video page of the match"
                    .to_string(),
                toast_type: ToastType::Warning,
            }));
        }
        Some(checksum) => {
            effects.push(DispatchedEffect::ShowToast(ToastDescriptor {
                id: "game-video-sequence".to_string(),
                content: "Sequence added to the video page of the match".to_string(),
                toast_type: ToastType::Success,
            }));
            effects.push(DispatchedEffect::Navigate {
                path: route_path::build_match_video_path(checksum),
            });
        }
    }

    (sequence, effects)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-settings-listeners.ts
pub const SETTINGS_LISTENER_EVENTS: &[&str] = &[server_push_messages::SETTINGS_UPDATED];

/// Handles `SettingsUpdated` push event.
pub fn handle_settings_updated_event(settings: AppSettings) -> DispatchedEffect {
    DispatchedEffect::Dispatch {
        action_type: "settings/updated".to_string(),
        payload: serde_json::json!({ "settings": settings }),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/web-socket-listeners/use-register-video-queue-listeners.ts
pub const VIDEO_QUEUE_LISTENER_EVENTS: &[&str] = &[
    server_push_messages::VIDEO_ADDED_TO_QUEUE,
    server_push_messages::VIDEOS_REMOVED_FROM_QUEUE,
    server_push_messages::VIDEO_UPDATED,
    server_push_messages::VIDEO_QUEUE_RESUMED,
    server_push_messages::VIDEO_QUEUE_PAUSED,
];

/// Handles video queue push messages.
pub fn handle_video_queue_event(
    event_name: &str,
    payload: serde_json::Value,
) -> Option<DispatchedEffect> {
    let action_type = match event_name {
        server_push_messages::VIDEO_ADDED_TO_QUEUE => "videos/videoAddedToQueue",
        server_push_messages::VIDEOS_REMOVED_FROM_QUEUE => "videos/videosRemovedFromQueue",
        server_push_messages::VIDEO_UPDATED => "videos/videoUpdated",
        server_push_messages::VIDEO_QUEUE_RESUMED => "videos/resumeQueue",
        server_push_messages::VIDEO_QUEUE_PAUSED => "videos/pauseQueue",
        _ => return None,
    };
    Some(DispatchedEffect::Dispatch {
        action_type: action_type.to_string(),
        payload,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/bootstrap/use-register-web-socket-listeners.ts
/// Returns all event names registered by `useRegisterWebSocketListeners`.
pub fn all_registered_web_socket_event_names() -> Vec<&'static str> {
    let mut events = Vec::new();
    events.extend_from_slice(ANALYSES_LISTENER_EVENTS);
    events.extend_from_slice(BAN_LISTENER_EVENTS);
    events.extend_from_slice(DOWNLOADS_LISTENER_EVENTS);
    events.extend_from_slice(SETTINGS_LISTENER_EVENTS);
    events.extend_from_slice(VIDEO_QUEUE_LISTENER_EVENTS);
    events.extend_from_slice(COUNTER_STRIKE_LISTENER_EVENTS);
    events
}
