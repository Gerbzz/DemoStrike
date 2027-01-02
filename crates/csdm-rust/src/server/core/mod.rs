//! Pure-Rust port of the `cs-demo-manager` WebSocket server core:
//! - Message protocol enums, envelopes, and handler registry (`messages/`)
//! - WebSocket connection/router state machine (`server`)
//! - Download, analysis, and video queues (`download_queue`, `analyses_listener`, `video_queue`)
//! - Background task schedulers (`tasks/`, `start_background_tasks`)
//! - Daemon startup, shutdown, database coordination, and idle monitor (`start_server`, `exit_daemon`, `idle_monitor/`)

pub mod abort_controller;
pub mod analyses_listener;
pub mod counter_strike;
pub mod download_queue;
pub mod ensure_database_connection;
pub mod exit_daemon;
pub mod get_error_code_from_error;
pub mod idle_monitor;
pub mod install_global_overrides;
pub mod messages;
pub mod port;
pub mod server;
pub mod server_setup;
pub mod start_background_tasks;
pub mod start_server;
pub mod stop_embedded_postgresql_if_unused;
pub mod tasks;
pub mod types;
pub mod update_settings_and_notify_renderer_process;
pub mod video_queue;

#[cfg(test)]
mod exit_daemon_test;
#[cfg(test)]
mod video_queue_test;

/// Exact list of all 36 TypeScript source files ported in `server::core`
/// (buckets: `"server"`, `"server/messages"`, `"server/tasks"`, `"server/idle-monitor"`).
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // server (18)
    "rust-candidate/upstream/cs-demo-manager/src/server/abort-controller.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/analyses-listener.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/counter-strike.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/download-queue.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/ensure-database-connection.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/exit-daemon.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/exit-daemon.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/get-error-code-from-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/install-global-overrides.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/port.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/server-setup.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/server.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/start-background-tasks.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/start-server.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/stop-embedded-postgresql-if-unused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/update-settings-and-notify-renderer-process.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/video-queue.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/video-queue.ts",
    // server/messages (11)
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/cli-client-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/game-client-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/game-server-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/identifiable-client-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/main-client-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/main-server-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/renderer-client-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/server-push-message-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/messages/shared-server-message-name.ts",
    // server/tasks (4)
    "rust-candidate/upstream/cs-demo-manager/src/server/tasks/check-for-new-banned-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/tasks/download-last-matches-if-necessary.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/tasks/download-last-valve-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/tasks/listen-for-counter-strike-closed.ts",
    // server/idle-monitor (3)
    "rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/create-idle-monitor.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/create-idle-monitor.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/idle-monitor.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use serde_json::{json, Value};

    use super::abort_controller::{AbortSignal, RendererAbortControllerStore};
    use super::analyses_listener::{
        AddDemosToAnalysesOptions, AnalysesListener, AnalyzeDemoCallbacks, AnalyzeDemoRequest,
        DemoAnalyzerBackend, InsertMatchRequest,
    };
    use super::counter_strike::{
        handle_counter_strike_error, handle_watch_demo_error, on_game_start, send_message_to_game,
    };
    use super::download_queue::{
        resolve_demo_archive_format, DownloadBackend, DownloadDemoQueue, DownloadFetchOutcome,
    };
    use super::ensure_database_connection::{DatabaseConnectionCoordinator, DatabaseConnector};
    use super::get_error_code_from_error::get_error_code_from_error;
    use super::install_global_overrides::{
        FetchClient, FetchClientError, GlobalFetchOverride, HttpRequest, HttpResponse,
    };
    use super::messages::{
        CliClientMessageName, FocusedPlayer, GameClientMessageName, GameServerMessageName,
        GameVideoSequencePayload, HandlerError, IdentifiableClientMessage, MainClientMessageName,
        MainServerMessageName, Message, RendererClientMessageName, ReplyErrorPayload,
        ServerPushMessageName, SharedServerMessageName,
    };
    use super::port::{parse_web_socket_server_port, DEFAULT_WEB_SOCKET_SERVER_PORT};
    use super::server::{
        parse_client_kind_from_url, ClientKind, ListenOutcome, MainReplyError, PortBindResult,
        RecordingClientSink, WebSocketServer,
    };
    use super::start_background_tasks::{BackgroundTasksManager, SCHEDULED_TASKS_INTERVAL_MS};
    use super::stop_embedded_postgresql_if_unused::stop_embedded_postgresql_if_unused;
    use super::tasks::{
        download_last_matches_if_necessary, download_last_valve_matches, BannedAccountsChecker,
        CounterStrikeClosedBackend, CounterStrikeClosedMonitor, StartupDownloadBackend,
        SteamBanCheckBackend, ValveMatchesBackend, CS_CHECK_INTERVAL_MS,
        CS_CHECK_INTERVAL_WHILE_RUNNING_MS, CS_MINIMAL_RUNNING_TIME_MS,
    };
    use super::types::{
        AnalysisStatus, AnalyzeSettings, ArchiveFormat, DaemonStatus, DatabaseSettings, DemoRecord,
        DemoSource, Download, DownloadSource, DownloadStatus, ErrorCode, Game, ServerError,
        ServerSettings, Size, TimestampName, ValveMatchRecord,
    };
    use super::update_settings_and_notify_renderer_process::{
        update_settings_and_notify_renderer_process, SettingsStore, UpdateSettingsOptions,
    };
    use super::PORTED_SOURCE_FILES;

    #[test]
    fn ported_source_files_manifest_has_exact_36_unique_entries() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 36);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 36);
    }

    #[test]
    fn message_name_enums_serialize_to_exact_wire_strings() {
        assert_eq!(
            serde_json::to_string(&CliClientMessageName::GetDaemonStatus).unwrap(),
            "\"get-daemon-status\""
        );
        assert_eq!(
            serde_json::to_string(&CliClientMessageName::AddVideoToQueue).unwrap(),
            "\"cli-add-video-to-queue\""
        );
        assert_eq!(
            serde_json::to_string(&RendererClientMessageName::InitializeApplication).unwrap(),
            "\"init-application\""
        );
        assert_eq!(
            serde_json::to_string(&RendererClientMessageName::ExportMatchesToXlsx).unwrap(),
            "\"export-matches-to-xslx\""
        );
        assert_eq!(
            serde_json::to_string(&RendererClientMessageName::UpdateChecksumTags).unwrap(),
            "\"update-checksums-tags\""
        );
        assert_eq!(
            serde_json::to_string(&MainClientMessageName::StartMinimizedMode).unwrap(),
            "\"start-minimized-mode\""
        );
        assert_eq!(
            serde_json::to_string(&MainServerMessageName::Download5EPlayDemoStarted).unwrap(),
            "\"download-5eplay-demo-started\""
        );
        assert_eq!(
            serde_json::to_string(&GameClientMessageName::AddVideoSequence).unwrap(),
            "\"add-video-sequence\""
        );
        assert_eq!(
            serde_json::to_string(&GameServerMessageName::PlayDemo).unwrap(),
            "\"playdemo\""
        );
        assert_eq!(
            serde_json::to_string(&ServerPushMessageName::AnalysisUpdated).unwrap(),
            "\"analysis-status-changed\""
        );
        assert_eq!(
            serde_json::to_string(&ServerPushMessageName::DownloadDemoError).unwrap(),
            "\"download-error\""
        );
        assert_eq!(
            serde_json::to_string(&SharedServerMessageName::ReplyError).unwrap(),
            "\"reply-error\""
        );

        // Round-trip all RendererClientMessageName variants through JSON and FromStr.
        for variant in RendererClientMessageName::ALL {
            let json = serde_json::to_string(&variant).unwrap();
            let decoded: RendererClientMessageName = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, variant);
            assert_eq!(variant.as_str().parse::<RendererClientMessageName>().unwrap(), variant);
        }
        assert_eq!(RendererClientMessageName::ALL.len(), 113);
    }

    #[test]
    fn message_envelope_omits_payload_when_none_and_round_trips_identifiable() {
        let empty = Message::<ServerPushMessageName, Value>::without_payload(
            ServerPushMessageName::StartingCounterStrike,
        );
        let serialized = serde_json::to_value(&empty).unwrap();
        assert_eq!(serialized, json!({ "name": "starting-counter-strike" }));
        assert!(serialized.get("payload").is_none());

        let seq = GameVideoSequencePayload {
            demo_path: "/demos/match.dem".to_owned(),
            checksum: Some("abc123".to_owned()),
            start_tick: 1200,
            end_tick: 2400,
            focused_player: Some(FocusedPlayer {
                steam_id: "76561198000000000".to_owned(),
                name: "s1mple".to_owned(),
            }),
        };
        let with_payload =
            Message::from_typed(ServerPushMessageName::AddVideoSequence, &seq).unwrap();
        let json_str = serde_json::to_string(&with_payload).unwrap();
        let parsed: Message<ServerPushMessageName, GameVideoSequencePayload> =
            serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed.name, ServerPushMessageName::AddVideoSequence);
        assert_eq!(parsed.payload, Some(seq));

        let identifiable = IdentifiableClientMessage::with_payload(
            CliClientMessageName::GetDaemonStatus,
            json!({ "verbose": true }),
            "uuid-42",
        );
        let raw = serde_json::to_string(&identifiable).unwrap();
        let back: IdentifiableClientMessage<CliClientMessageName, Value> =
            serde_json::from_str(&raw).unwrap();
        assert_eq!(back.uuid, "uuid-42");
        assert_eq!(back.name, CliClientMessageName::GetDaemonStatus);
    }

    #[test]
    fn router_dispatches_renderer_cli_probe_main_and_game_messages() {
        let server = WebSocketServer::new(false);
        server.listen_in_memory(4574);

        // Register handlers across all 5 registries.
        server.renderer_handlers_mut(|reg| {
            reg.register(RendererClientMessageName::GetDatabaseSize.as_str(), |_, _| {
                Ok(json!(4096))
            });
            reg.register(RendererClientMessageName::ResetDatabase.as_str(), |_, _| {
                Err(HandlerError::Code(ErrorCode::AccessDenied))
            });
        });
        server.cli_handlers_mut(|reg| {
            reg.register(
                CliClientMessageName::GetDaemonStatus.as_str(),
                |_, ctx| {
                    Ok(json!({
                        "clientId": ctx.and_then(|c| c.client_id.clone())
                    }))
                },
            );
        });
        server.probe_handlers_mut(|reg| {
            reg.register(CliClientMessageName::GetDaemonStatus.as_str(), |_, _| {
                Ok(json!({ "version": "3.0.0", "busy": false, "clientCount": 0, "isDev": false }))
            });
        });
        server.main_handlers_mut(|reg| {
            reg.register(MainClientMessageName::StartMinimizedMode.as_str(), |_, _| {
                Ok(json!(true))
            });
        });
        let game_handled = Arc::new(AtomicUsize::new(0));
        let game_handled_clone = Arc::clone(&game_handled);
        server.game_handlers_mut(|reg| {
            reg.register(GameClientMessageName::AddVideoSequence.as_str(), move |_, _| {
                game_handled_clone.fetch_add(1, Ordering::SeqCst);
                Ok(Value::Null)
            });
        });

        // Connect all client types and verify probe is excluded from get_client_count().
        let renderer_sink = RecordingClientSink::new();
        let main_sink = RecordingClientSink::new();
        let cli_sink = RecordingClientSink::new();
        let probe_sink = RecordingClientSink::new();
        let game_sink = RecordingClientSink::new();

        let renderer = server
            .on_connection(Some("/?process=renderer"), renderer_sink.clone())
            .unwrap();
        let main = server
            .on_connection(Some("/?process=main"), main_sink.clone())
            .unwrap();
        let cli = server
            .on_connection(Some("/?process=cli"), cli_sink.clone())
            .unwrap();
        let probe = server
            .on_connection(Some("/?process=probe"), probe_sink.clone())
            .unwrap();
        let game = server
            .on_connection(Some("/"), game_sink.clone())
            .unwrap();

        assert_eq!(server.get_client_count(), 4);
        assert_eq!(server.get_cli_client_count(), 1);
        assert!(server.is_cli_client_connected(cli.client_id.as_deref().unwrap()));
        assert!(server.is_game_connected());

        // 1. Renderer success + ReplyError
        server.handle_incoming_message(
            &renderer,
            &json!({ "name": "get-database-size", "uuid": "r-1" }).to_string(),
        );
        server.handle_incoming_message(
            &renderer,
            &json!({ "name": "reset-database", "uuid": "r-2" }).to_string(),
        );
        server.handle_incoming_message(
            &renderer,
            &json!({ "name": "nonexistent-msg", "uuid": "r-3" }).to_string(),
        );
        let renderer_replies = renderer_sink.parsed_messages();
        assert_eq!(renderer_replies.len(), 2);
        assert_eq!(renderer_replies[0]["name"], "reply");
        assert_eq!(renderer_replies[0]["payload"], 4096);
        assert_eq!(renderer_replies[0]["uuid"], "r-1");
        assert_eq!(renderer_replies[1]["name"], "reply-error");
        assert_eq!(renderer_replies[1]["payload"], ErrorCode::AccessDenied.as_u16());
        assert_eq!(renderer_replies[1]["uuid"], "r-2");

        // 2. CLI passes clientId in HandlerContext
        server.handle_incoming_message(
            &cli,
            &json!({ "name": "get-daemon-status", "uuid": "c-1" }).to_string(),
        );
        let cli_replies = cli_sink.parsed_messages();
        assert_eq!(cli_replies.len(), 1);
        assert_eq!(cli_replies[0]["payload"]["clientId"], cli.client_id.as_deref().unwrap());

        // 3. Probe only allows probe_handlers (not CLI-only handlers)
        server.handle_incoming_message(
            &probe,
            &json!({ "name": "get-daemon-status", "uuid": "p-1" }).to_string(),
        );
        server.handle_incoming_message(
            &probe,
            &json!({ "name": "cli-watch-demo", "uuid": "p-2" }).to_string(),
        );
        let probe_replies = probe_sink.parsed_messages();
        assert_eq!(probe_replies.len(), 1);
        assert_eq!(probe_replies[0]["uuid"], "p-1");

        // 4. Main bidirectional request/reply correlation
        let handle = server
            .send_to_main_and_wait_handle(&Message::without_payload(
                MainServerMessageName::GetScreenSize,
            ))
            .unwrap();
        let sent_to_main = main_sink.parsed_messages();
        assert_eq!(sent_to_main.len(), 1);
        assert_eq!(sent_to_main[0]["name"], "get-screen-size");
        assert_eq!(sent_to_main[0]["uuid"], handle.uuid);

        server.handle_incoming_message(
            &main,
            &json!({
                "name": "reply",
                "uuid": handle.uuid,
                "payload": { "width": 2560, "height": 1440 }
            })
            .to_string(),
        );
        let screen_size: Size =
            serde_json::from_value(handle.wait_timeout(Duration::from_millis(100)).unwrap())
                .unwrap();
        assert_eq!(screen_size, Size { width: 2560, height: 1440 });

        // Main reply-error rejection
        let err_handle = server
            .send_to_main_and_wait_handle(&Message::without_payload(
                MainServerMessageName::GetScreenSize,
            ))
            .unwrap();
        server.handle_incoming_message(
            &main,
            &json!({
                "name": "reply-error",
                "uuid": err_handle.uuid,
                "payload": ErrorCode::UnknownError.as_u16()
            })
            .to_string(),
        );
        assert_eq!(
            err_handle.wait_timeout(Duration::from_millis(100)),
            Err(MainReplyError::Rejected(ReplyErrorPayload::Code(
                ErrorCode::UnknownError
            )))
        );

        // 5. Game listener + game handler without sending a reply
        let listener_hits = Arc::new(AtomicUsize::new(0));
        let listener_hits_clone = Arc::clone(&listener_hits);
        server.add_game_message_listener(GameClientMessageName::AddVideoSequence, move |_| {
            listener_hits_clone.fetch_add(1, Ordering::SeqCst);
        });
        server.handle_incoming_message(
            &game,
            &json!({ "name": "add-video-sequence", "payload": { "demoPath": "a.dem" } }).to_string(),
        );
        assert_eq!(listener_hits.load(Ordering::SeqCst), 1);
        assert_eq!(game_handled.load(Ordering::SeqCst), 1);
        assert!(game_sink.messages().is_empty());

        // 6. CLI disconnect hook runs and closes cleanly
        let disconnected_ids = Arc::new(Mutex::new(Vec::<String>::new()));
        let disconnected_clone = Arc::clone(&disconnected_ids);
        server.on_cli_disconnect(move |cid| {
            disconnected_clone.lock().unwrap().push(cid.to_owned());
        });
        server.on_disconnect(&cli);
        assert_eq!(server.get_cli_client_count(), 0);
        assert_eq!(
            *disconnected_ids.lock().unwrap(),
            vec![cli.client_id.clone().unwrap()]
        );

        // Closing terminates remaining sockets
        server.close();
        assert!(!server.is_listening());
        assert!(renderer_sink.is_terminated());
        assert!(main_sink.is_terminated());
        assert!(game_sink.is_terminated());
    }

    #[test]
    fn port_validation_and_eaddrinuse_fallback_behave_faithfully() {
        assert_eq!(parse_web_socket_server_port(None), DEFAULT_WEB_SOCKET_SERVER_PORT);
        assert_eq!(parse_web_socket_server_port(Some("0")), DEFAULT_WEB_SOCKET_SERVER_PORT);
        assert_eq!(parse_web_socket_server_port(Some("70000")), DEFAULT_WEB_SOCKET_SERVER_PORT);
        assert_eq!(parse_web_socket_server_port(Some("abc")), DEFAULT_WEB_SOCKET_SERVER_PORT);
        assert_eq!(parse_web_socket_server_port(Some("5555")), 5555);

        assert_eq!(parse_client_kind_from_url(Some("/?process=main")).unwrap(), ClientKind::Main);
        assert_eq!(parse_client_kind_from_url(Some("/?process=renderer")).unwrap(), ClientKind::Renderer);
        assert_eq!(parse_client_kind_from_url(Some("/?process=cli")).unwrap(), ClientKind::Cli);
        assert_eq!(parse_client_kind_from_url(Some("/?process=probe")).unwrap(), ClientKind::Probe);
        assert_eq!(parse_client_kind_from_url(Some("/?foo=bar")).unwrap(), ClientKind::Game);
        assert!(parse_client_kind_from_url(None).is_err());

        // Same-flavor daemon already running -> DuplicateDaemonRunning
        let prod_server = WebSocketServer::new(false);
        let outcome = prod_server
            .listen_with_hooks(
                |_| PortBindResult::AddrInUse,
                |_| {
                    Some(DaemonStatus {
                        version: "3.0.0".to_owned(),
                        busy: false,
                        client_count: 1,
                        is_dev: false,
                    })
                },
            )
            .unwrap();
        assert!(matches!(outcome, ListenOutcome::DuplicateDaemonRunning { .. }));

        // Different-flavor daemon on port -> falls back to port 0 (ephemeral)
        let dev_server = WebSocketServer::new(true);
        let outcome = dev_server
            .listen_with_hooks(
                |port| {
                    if port == 0 {
                        PortBindResult::Bound(49152)
                    } else {
                        PortBindResult::AddrInUse
                    }
                },
                |_| {
                    Some(DaemonStatus {
                        version: "3.0.0".to_owned(),
                        busy: false,
                        client_count: 1,
                        is_dev: false,
                    })
                },
            )
            .unwrap();
        assert_eq!(outcome, ListenOutcome::Listening { port: 49152 });
        assert_eq!(dev_server.get_bound_port().unwrap(), 49152);
    }

    #[test]
    fn analyses_listener_multi_client_ownership_and_corrupted_fallback() {
        let server = WebSocketServer::new(false);
        let sink = RecordingClientSink::new();
        let _ = server.on_connection(Some("/?process=renderer"), sink.clone());

        let demo1 = DemoRecord {
            checksum: "chk1".to_owned(),
            game: Game::Cs2,
            file_path: "/demos/d1.dem".to_owned(),
            name: "d1.dem".to_owned(),
            source: DemoSource::Valve,
            date: "2026-01-01T00:00:00Z".to_owned(),
            map_name: "de_mirage".to_owned(),
        };
        let demo2 = DemoRecord {
            checksum: "chk2".to_owned(),
            ..demo1.clone()
        };

        let mut listener = AnalysesListener::new();
        listener.add_demos_to_analyses(
            &[demo1.clone(), demo2.clone()],
            AddDemosToAnalysesOptions {
                analyze_positions: Some(true),
                client_id: Some("cli-1".to_owned()),
            },
            &server,
        );
        // Second client also queues demo1 -> shared ownership on chk1.
        listener.add_demos_to_analyses(
            std::slice::from_ref(&demo1),
            AddDemosToAnalysesOptions {
                analyze_positions: None,
                client_id: Some("cli-2".to_owned()),
            },
            &server,
        );

        // cli-1 disconnects: chk2 is canceled, chk1 survives for cli-2.
        let removed = listener.remove_demos_added_by_client("cli-1", &server);
        assert_eq!(removed, vec!["chk2".to_owned()]);
        assert_eq!(listener.get_analyses().len(), 1);
        assert_eq!(listener.get_analyses()[0].demo_checksum, "chk1");

        struct CorruptedAnalyzer;
        impl DemoAnalyzerBackend for CorruptedAnalyzer {
            fn analyze_settings(&self) -> AnalyzeSettings {
                AnalyzeSettings {
                    max_concurrent_analyses: Some(2),
                    analyze_positions: false,
                    compute_time_to_damage: false,
                }
            }
            fn analyze_demo(
                &self,
                _req: &AnalyzeDemoRequest,
                cb: &mut dyn AnalyzeDemoCallbacks,
            ) -> Result<(), ServerError> {
                cb.on_map_geometry_download("de_mirage");
                Err(ServerError::CorruptedDemo("unexpected EOF".to_owned()))
            }
            fn insert_match(&self, req: &InsertMatchRequest) -> Result<Value, ServerError> {
                Ok(json!({ "checksum": req.checksum }))
            }
        }

        let completed = listener.process_pending_analyses(&server, &CorruptedAnalyzer);
        assert_eq!(completed.len(), 1);
        // Corrupted demo still ran insert_match and ended in InsertSuccess!
        assert_eq!(completed[0].status, AnalysisStatus::InsertSuccess);
        assert!(completed[0].output.contains("Downloading the map geometry of de_mirage"));
    }

    #[test]
    fn download_queue_validation_progress_throttling_and_valve_info() {
        assert_eq!(
            resolve_demo_archive_format("https://cdn.example/match.dem.zst?token=123").unwrap(),
            ArchiveFormat::Zst
        );
        assert!(resolve_demo_archive_format("https://cdn.example/match.dem").is_err());

        struct MockDownloadBackend {
            folder: PathBuf,
            written_info: Mutex<Vec<(PathBuf, Vec<u8>)>>,
            inserted_history: Mutex<Vec<String>>,
        }
        impl DownloadBackend for MockDownloadBackend {
            fn assert_and_get_download_folder_path(&self) -> Result<PathBuf, ServerError> {
                Ok(self.folder.clone())
            }
            fn is_download_link_expired(&self, demo_url: &str) -> Result<bool, ServerError> {
                Ok(demo_url.contains("expired"))
            }
            fn path_exists(&self, _path: &Path) -> bool {
                false
            }
            fn find_partial_files(&self, _dir: &Path, _ext: &str) -> Result<Vec<PathBuf>, ServerError> {
                Ok(Vec::new())
            }
            fn remove_path(&self, _path: &Path) -> Result<(), ServerError> {
                Ok(())
            }
            fn fetch_and_extract_demo(
                &self,
                _url: &str,
                _format: ArchiveFormat,
                _partial: &Path,
                _signal: &AbortSignal,
                on_chunk: &mut dyn FnMut(u64, u64),
            ) -> Result<DownloadFetchOutcome, ServerError> {
                on_chunk(5, 1000); // 0.5% -> throttled
                on_chunk(500, 1000); // 50% -> emitted
                on_chunk(1000, 1000); // 100% -> emitted
                Ok(DownloadFetchOutcome::Downloaded)
            }
            fn move_file(&self, _from: &Path, _to: &Path) -> Result<(), ServerError> {
                Ok(())
            }
            fn write_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), ServerError> {
                self.written_info
                    .lock()
                    .unwrap()
                    .push((path.to_path_buf(), bytes.to_vec()));
                Ok(())
            }
            fn get_demo_from_file_path(&self, demo_path: &Path) -> Result<DemoRecord, ServerError> {
                Ok(DemoRecord {
                    checksum: "valve-chk-1".to_owned(),
                    game: Game::Cs2,
                    file_path: demo_path.to_string_lossy().into_owned(),
                    name: "match_001.dem".to_owned(),
                    source: DemoSource::Valve,
                    date: "2026-01-01T00:00:00Z".to_owned(),
                    map_name: "de_inferno".to_owned(),
                })
            }
            fn insert_demos(&self, _demos: &[DemoRecord]) -> Result<(), ServerError> {
                Ok(())
            }
            fn insert_download_history(&self, match_id: &str) -> Result<(), ServerError> {
                self.inserted_history.lock().unwrap().push(match_id.to_owned());
                Ok(())
            }
            fn load_demo_by_path(&self, demo_path: &Path) -> Result<DemoRecord, ServerError> {
                self.get_demo_from_file_path(demo_path)
            }
            fn current_demos_folder_path(&self) -> Option<PathBuf> {
                Some(self.folder.clone())
            }
            fn analyze_downloaded_demos(&self) -> bool {
                true
            }
        }

        let server = WebSocketServer::new(false);
        let sink = RecordingClientSink::new();
        let _ = server.on_connection(Some("/?process=renderer"), sink.clone());

        let backend = MockDownloadBackend {
            folder: PathBuf::from("/downloads"),
            written_info: Mutex::new(Vec::new()),
            inserted_history: Mutex::new(Vec::new()),
        };

        let valve_match = ValveMatchRecord {
            id: "m-1".to_owned(),
            demo_checksum: None,
            name: "match_001".to_owned(),
            game: Game::Cs2,
            map_name: "de_inferno".to_owned(),
            date: "2026-01-01T00:00:00Z".to_owned(),
            demo_url: "https://replay.valve.net/match_001.dem.bz2".to_owned(),
            sharecode: "CSGO-XXXX".to_owned(),
            download_status: DownloadStatus::NotDownloaded,
            protobuf_bytes: Some(vec![1, 2, 3, 4]),
        };

        let mut queue = DownloadDemoQueue::new();
        let mut analyses = AnalysesListener::new();
        let dl = Download::from_valve_match(&valve_match);

        queue.add_download(dl.clone(), &server, &backend).unwrap();
        // Duplicate rejected
        assert_eq!(
            queue.add_download(dl, &server, &backend).unwrap_err().error_code(),
            ErrorCode::MatchAlreadyInDownloadQueue
        );

        queue.process_all_downloads(&server, &backend, Some(&mut analyses));
        assert!(!queue.has_downloads());
        assert_eq!(backend.written_info.lock().unwrap().len(), 1);
        assert_eq!(*backend.inserted_history.lock().unwrap(), vec!["m-1"]);
        assert!(analyses.has_pending_analyses());

        let progress_msgs: Vec<Value> = sink
            .parsed_messages()
            .into_iter()
            .filter(|m| m["name"] == "download-demo-progress")
            .collect();
        // Only 50% and 100% emitted (0.5% throttled)
        assert_eq!(progress_msgs.len(), 2);
    }

    #[test]
    fn abort_controller_global_overrides_and_supporting_helpers() {
        // Renderer abort controller auto-aborts predecessor
        let store = RendererAbortControllerStore::new();
        let c1 = store.create();
        let s1 = c1.signal();
        let c2 = store.create();
        assert!(s1.is_aborted());
        assert!(!c2.is_aborted());
        store.abort();
        assert!(c2.is_aborted());

        // GlobalFetchOverride dev header + NetworkError mapping
        struct MockFetch {
            fail_network: bool,
            captured: Mutex<Option<HttpRequest>>,
        }
        impl FetchClient for MockFetch {
            fn fetch(&self, req: HttpRequest) -> Result<HttpResponse, FetchClientError> {
                *self.captured.lock().unwrap() = Some(req);
                if self.fail_network {
                    Err(FetchClientError::NetworkTypeError("dns failed".to_owned()))
                } else {
                    Ok(HttpResponse {
                        status: 200,
                        headers: BTreeMap::new(),
                        body: b"ok".to_vec(),
                    })
                }
            }
        }
        let client = MockFetch {
            fail_network: true,
            captured: Mutex::new(None),
        };
        let wrapper = GlobalFetchOverride::new(client, true);
        let req = HttpRequest::get("https://example.com").with_header("Authorization", "Bearer X");
        let err = wrapper.fetch(req, None).unwrap_err();
        assert_eq!(get_error_code_from_error(&err), ErrorCode::NetworkError);

        // DatabaseConnectionCoordinator
        struct MockDb {
            connected: AtomicBool,
            connect_calls: AtomicUsize,
        }
        impl DatabaseConnector for MockDb {
            fn is_database_connected(&self) -> bool {
                self.connected.load(Ordering::SeqCst)
            }
            fn connect_database(&self, _s: Option<&DatabaseSettings>) -> Result<(), ServerError> {
                self.connect_calls.fetch_add(1, Ordering::SeqCst);
                self.connected.store(true, Ordering::SeqCst);
                Ok(())
            }
        }
        let db = MockDb {
            connected: AtomicBool::new(false),
            connect_calls: AtomicUsize::new(0),
        };
        let coord = DatabaseConnectionCoordinator::new();
        coord.ensure_database_connection(&db).unwrap();
        coord.ensure_database_connection(&db).unwrap();
        assert_eq!(db.connect_calls.load(Ordering::SeqCst), 1);

        // stop_embedded_postgresql_if_unused
        let srv = WebSocketServer::new(false);
        let cli_conn = srv
            .on_connection(Some("/?process=cli"), RecordingClientSink::new())
            .unwrap();
        assert!(!stop_embedded_postgresql_if_unused(&srv, || Ok(())).unwrap());
        srv.on_disconnect(&cli_conn);
        assert!(stop_embedded_postgresql_if_unused(&srv, || Ok(())).unwrap());

        // update_settings_and_notify_renderer_process
        struct InMemSettings(Mutex<Value>);
        impl SettingsStore for InMemSettings {
            fn read_settings(&self) -> Result<Value, ServerError> {
                Ok(self.0.lock().unwrap().clone())
            }
            fn write_settings(&self, v: &Value) -> Result<(), ServerError> {
                *self.0.lock().unwrap() = v.clone();
                Ok(())
            }
        }
        let renderer_sink = RecordingClientSink::new();
        let _ = srv.on_connection(Some("/?process=renderer"), renderer_sink.clone());
        let settings_store = InMemSettings(Mutex::new(json!({ "folders": ["a", "b"], "theme": "dark" })));
        let updated = update_settings_and_notify_renderer_process(
            &json!({ "folders": ["c"] }),
            Some(UpdateSettingsOptions { preserve_source_array: true }),
            &settings_store,
            &srv,
        )
        .unwrap();
        assert_eq!(updated["folders"], json!(["c"]));
        assert_eq!(updated["theme"], "dark");
        assert_eq!(renderer_sink.parsed_messages()[0]["name"], "settings-updated");

        // Counter-strike helpers
        on_game_start(&srv);
        let cs_err = handle_counter_strike_error(
            &srv,
            &ServerError::coded_for_game(ErrorCode::GameError, Game::Cs2, "crash"),
        );
        assert_eq!(cs_err.error_code, ErrorCode::GameError);
        assert_eq!(cs_err.game, Some(Game::Cs2));
        let watch_err = handle_watch_demo_error(
            &srv,
            &ServerError::coded(ErrorCode::DemoNotFound, "missing"),
            "/demos/a.dem",
        );
        assert_eq!(watch_err.demo_path, "/demos/a.dem");

        // send_message_to_game without game connected returns CounterStrikeNotConnected
        let res = send_message_to_game::<fn(Option<Value>)>(
            &srv,
            &Message::without_payload(GameServerMessageName::CapturePlayerView),
            GameClientMessageName::CapturePlayerViewResult,
            Duration::from_millis(10),
            None,
        );
        assert_eq!(res.unwrap_err().error_code(), ErrorCode::CounterStrikeNotConnected);
    }

    #[test]
    fn background_tasks_cs_closed_and_ban_checker_work_end_to_end() {
        let server = WebSocketServer::new(false);
        server.listen_in_memory(4574);
        let main_sink = RecordingClientSink::new();
        let _ = server.on_connection(Some("/?process=main"), main_sink.clone());

        // 1. BannedAccountsChecker broadcasts new bans & deduplicates non-network errors
        struct MockBanBackend {
            fail: AtomicBool,
            timestamps_updated: AtomicUsize,
        }
        impl SteamBanCheckBackend for MockBanBackend {
            fn is_timestamp_expired(&self, _name: TimestampName) -> Result<bool, ServerError> {
                Ok(true)
            }
            fn sync_steam_accounts_with_players(&self) -> Result<Vec<String>, ServerError> {
                if self.fail.load(Ordering::SeqCst) {
                    return Err(ServerError::coded(ErrorCode::SteamApiForbidden, "forbidden"));
                }
                Ok(vec!["76561198000000001".to_owned()])
            }
            fn update_steam_accounts_from_steam(
                &self,
                steam_ids: &[String],
            ) -> Result<Vec<String>, ServerError> {
                Ok(steam_ids.to_vec())
            }
            fn update_timestamp(&self, _name: TimestampName) -> Result<(), ServerError> {
                self.timestamps_updated.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
        }
        let ban_backend = MockBanBackend {
            fail: AtomicBool::new(false),
            timestamps_updated: AtomicUsize::new(0),
        };
        let mut checker = BannedAccountsChecker::new();
        let banned = checker.check_for_new_banned_steam_accounts(&server, &ban_backend);
        assert_eq!(banned.len(), 1);
        assert_eq!(main_sink.take_messages().len(), 1);

        ban_backend.fail.store(true, Ordering::SeqCst);
        checker.check_for_new_banned_steam_accounts(&server, &ban_backend);
        checker.check_for_new_banned_steam_accounts(&server, &ban_backend);
        // Error broadcast only once!
        assert_eq!(main_sink.take_messages().len(), 1);
        assert!(checker.error_has_been_notified());
        assert_eq!(ban_backend.timestamps_updated.load(Ordering::SeqCst), 3);

        // 2. CounterStrikeClosedMonitor triggers main notification after >20min run
        struct MockCsClosed {
            running: AtomicBool,
        }
        impl CounterStrikeClosedBackend for MockCsClosed {
            fn is_counter_strike_running(&self) -> Result<bool, ServerError> {
                Ok(self.running.load(Ordering::SeqCst))
            }
            fn get_settings(&self) -> Result<ServerSettings, ServerError> {
                let mut s = ServerSettings::default();
                s.download.download_valve_demos_in_background = true;
                Ok(s)
            }
            fn download_last_valve_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(vec![Download {
                    source: DownloadSource::Valve,
                    game: Game::Cs2,
                    match_id: "m1".to_owned(),
                    file_name: "m1".to_owned(),
                    demo_url: "https://example/m1.dem.bz2".to_owned(),
                    match_data: Value::Null,
                    match_date: None,
                    protobuf_bytes: None,
                }])
            }
            fn download_last_faceit_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
            fn download_last_5eplay_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
            fn download_last_renown_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
        }
        let cs_backend = MockCsClosed {
            running: AtomicBool::new(true),
        };
        let mut cs_mon = CounterStrikeClosedMonitor::new();
        cs_mon.listen_for_counter_strike_closed();
        cs_mon
            .check_if_counter_strike_has_been_closed(1_000, &server, &cs_backend)
            .unwrap();
        assert_eq!(cs_mon.current_interval_ms(), CS_CHECK_INTERVAL_WHILE_RUNNING_MS);

        cs_backend.running.store(false, Ordering::SeqCst);
        cs_mon
            .check_if_counter_strike_has_been_closed(
                1_000 + CS_MINIMAL_RUNNING_TIME_MS + 1,
                &server,
                &cs_backend,
            )
            .unwrap();
        assert_eq!(cs_mon.current_interval_ms(), CS_CHECK_INTERVAL_MS);
        let main_msgs = main_sink.parsed_messages();
        assert_eq!(main_msgs.len(), 1);
        assert_eq!(main_msgs[0]["name"], "download-valve-demo-started");
        assert_eq!(main_msgs[0]["payload"], 1);

        // 3. Startup downloads & BackgroundTasksManager idempotency + hourly schedule
        struct MockStartupBackend;
        impl StartupDownloadBackend for MockStartupBackend {
            fn get_settings(&self) -> Result<ServerSettings, ServerError> {
                Ok(ServerSettings::default())
            }
            fn delete_old_download_histories(&self) -> Result<(), ServerError> {
                Ok(())
            }
            fn is_counter_strike_running(&self) -> Result<bool, ServerError> {
                Ok(false)
            }
            fn download_last_valve_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
            fn download_last_faceit_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
            fn download_last_renown_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
            fn download_last_5eplay_matches(&self) -> Result<Vec<Download>, ServerError> {
                Ok(Vec::new())
            }
        }
        assert!(download_last_matches_if_necessary(&MockStartupBackend).is_ok());

        let mut bg = BackgroundTasksManager::new();
        assert!(bg
            .start_background_tasks(0, &server, &MockStartupBackend, &ban_backend)
            .unwrap());
        // Second call is a no-op while already started.
        assert!(!bg
            .start_background_tasks(100, &server, &MockStartupBackend, &ban_backend)
            .unwrap());
        assert!(!bg.tick_scheduled_tasks(SCHEDULED_TASKS_INTERVAL_MS - 1, &server, &ban_backend));
        assert!(bg.tick_scheduled_tasks(SCHEDULED_TASKS_INTERVAL_MS, &server, &ban_backend));
        bg.stop_background_tasks();
        assert!(!bg.is_started());

        // 4. download_last_valve_matches emits error push cleanly on failure
        struct FailingValveBackend;
        impl ValveMatchesBackend for FailingValveBackend {
            fn fetch_last_valve_matches(
                &self,
                _on_steam_id_detected: &mut dyn FnMut(&str),
            ) -> Result<Vec<ValveMatchRecord>, ServerError> {
                Err(ServerError::coded(
                    ErrorCode::BoilerSteamNotRunningOrLoggedIn,
                    "steam offline",
                ))
            }
            fn fetch_download_history_match_ids(&self) -> Result<Vec<String>, ServerError> {
                Ok(Vec::new())
            }
        }
        struct UnusedDownloadBackend;
        impl DownloadBackend for UnusedDownloadBackend {
            fn assert_and_get_download_folder_path(&self) -> Result<PathBuf, ServerError> {
                Ok(PathBuf::from("/tmp"))
            }
            fn is_download_link_expired(&self, _: &str) -> Result<bool, ServerError> {
                Ok(false)
            }
            fn path_exists(&self, _: &Path) -> bool {
                false
            }
            fn find_partial_files(&self, _: &Path, _: &str) -> Result<Vec<PathBuf>, ServerError> {
                Ok(Vec::new())
            }
            fn remove_path(&self, _: &Path) -> Result<(), ServerError> {
                Ok(())
            }
            fn fetch_and_extract_demo(
                &self,
                _: &str,
                _: ArchiveFormat,
                _: &Path,
                _: &AbortSignal,
                _: &mut dyn FnMut(u64, u64),
            ) -> Result<DownloadFetchOutcome, ServerError> {
                Ok(DownloadFetchOutcome::Downloaded)
            }
            fn move_file(&self, _: &Path, _: &Path) -> Result<(), ServerError> {
                Ok(())
            }
            fn write_bytes(&self, _: &Path, _: &[u8]) -> Result<(), ServerError> {
                Ok(())
            }
            fn get_demo_from_file_path(&self, _: &Path) -> Result<DemoRecord, ServerError> {
                unreachable!()
            }
            fn insert_demos(&self, _: &[DemoRecord]) -> Result<(), ServerError> {
                Ok(())
            }
            fn insert_download_history(&self, _: &str) -> Result<(), ServerError> {
                Ok(())
            }
            fn load_demo_by_path(&self, _: &Path) -> Result<DemoRecord, ServerError> {
                unreachable!()
            }
            fn current_demos_folder_path(&self) -> Option<PathBuf> {
                None
            }
            fn analyze_downloaded_demos(&self) -> bool {
                false
            }
        }
        let renderer_sink = RecordingClientSink::new();
        let _ = server.on_connection(Some("/?process=renderer"), renderer_sink.clone());
        let mut dl_queue = DownloadDemoQueue::new();
        let added = download_last_valve_matches(
            &server,
            &mut dl_queue,
            &UnusedDownloadBackend,
            &FailingValveBackend,
        );
        assert!(added.is_empty());
        let pushed = renderer_sink.parsed_messages();
        assert_eq!(pushed[0]["name"], "fetch-last-valve-matches-start");
        assert_eq!(pushed[1]["name"], "fetch-last-valve-matches-error");
        assert_eq!(
            pushed[1]["payload"],
            ErrorCode::BoilerSteamNotRunningOrLoggedIn.as_u16()
        );
    }

    #[test]
    fn start_server_bootstrap_and_double_signal_exit() {
        use super::exit_daemon::{DaemonExitHooks, DaemonExiter};
        use super::install_global_overrides::is_global_overrides_installed;
        use super::server_setup::{current_process_name, SERVER_PROCESS_NAME};
        use super::start_server::{
            handle_shutdown_signal, start_server, DaemonSignal, DaemonStartHooks,
            StartServerOutcome,
        };
        use super::types::DaemonInfo;

        struct MockStartHooks {
            wrote_info: Mutex<Option<DaemonInfo>>,
            idle_started: AtomicBool,
            exited: Mutex<Vec<i32>>,
        }
        impl DaemonStartHooks for MockStartHooks {
            fn version(&self) -> &str {
                "3.14.0"
            }
            fn pid(&self) -> u32 {
                4242
            }
            fn bind_port(&self, port: u16) -> PortBindResult {
                PortBindResult::Bound(port)
            }
            fn probe_daemon(&self, _port: u16) -> Option<DaemonStatus> {
                None
            }
            fn write_daemon_info_file(&self, info: &DaemonInfo) -> Result<(), ServerError> {
                *self.wrote_info.lock().unwrap() = Some(info.clone());
                Ok(())
            }
            fn start_idle_monitor(&self) {
                self.idle_started.store(true, Ordering::SeqCst);
            }
            fn exit_process(&self, exit_code: i32) {
                self.exited.lock().unwrap().push(exit_code);
            }
            fn log_error(&self, _message: &str) {}
        }

        let server = WebSocketServer::new(false);
        let hooks = MockStartHooks {
            wrote_info: Mutex::new(None),
            idle_started: AtomicBool::new(false),
            exited: Mutex::new(Vec::new()),
        };

        let outcome = start_server(&server, &hooks);
        assert!(matches!(outcome, StartServerOutcome::Started(_)));
        assert_eq!(current_process_name().as_deref(), Some(SERVER_PROCESS_NAME));
        assert!(is_global_overrides_installed());
        assert!(hooks.idle_started.load(Ordering::SeqCst));
        let info = hooks.wrote_info.lock().unwrap().clone().unwrap();
        assert_eq!(info.pid, 4242);
        assert_eq!(info.version, "3.14.0");

        // Double signal while exiting exits immediately with code 1.
        struct SimpleExitHooks(Mutex<Vec<i32>>);
        impl DaemonExitHooks for SimpleExitHooks {
            fn stop_background_tasks(&self) {}
            fn delete_daemon_info_file(&self, _pid: u32) -> Result<(), ServerError> {
                Ok(())
            }
            fn close_server(&self) -> Result<(), ServerError> {
                Ok(())
            }
            fn destroy_database_connection(&self) -> Result<(), ServerError> {
                Ok(())
            }
            fn stop_embedded_postgresql(&self) -> Result<(), ServerError> {
                Ok(())
            }
            fn log_error(&self, _msg: &str) {}
            fn exit_process(&self, code: i32) {
                self.0.lock().unwrap().push(code);
            }
        }
        let exiter = DaemonExiter::new();
        let exit_hooks = Arc::new(SimpleExitHooks(Mutex::new(Vec::new())));
        assert_eq!(
            handle_shutdown_signal(DaemonSignal::SigInt, &exiter, exit_hooks.clone()),
            0
        );
        assert_eq!(
            handle_shutdown_signal(DaemonSignal::SigTerm, &exiter, exit_hooks.clone()),
            1
        );
        assert_eq!(*exit_hooks.0.lock().unwrap(), vec![0, 1]);
    }
}
