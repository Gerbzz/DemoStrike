// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/create-idle-monitor.test.ts

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use super::create_idle_monitor::{
    create_idle_monitor, IDLE_CHECK_INTERVAL_MS, MAX_CONSECUTIVE_IDLE_CHECKS,
};
use super::idle_monitor::{has_work_in_progress, start_idle_monitor};
use super::super::server::{RecordingClientSink, WebSocketServer};

#[test]
fn calls_on_idle_after_consecutive_idle_checks() {
    let idle_calls = Arc::new(AtomicUsize::new(0));
    let idle_calls_clone = Arc::clone(&idle_calls);

    let mut monitor = create_idle_monitor(
        || false,
        move || {
            idle_calls_clone.fetch_add(1, Ordering::SeqCst);
        },
    );
    monitor.start();

    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * u64::from(MAX_CONSECUTIVE_IDLE_CHECKS - 1));
    assert_eq!(idle_calls.load(Ordering::SeqCst), 0);

    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS);
    assert_eq!(idle_calls.load(Ordering::SeqCst), 1);

    monitor.stop();
}

#[test]
fn does_not_call_on_idle_while_busy_and_resets_count_on_activity() {
    let is_busy = Arc::new(AtomicBool::new(true));
    let is_busy_clone = Arc::clone(&is_busy);
    let idle_calls = Arc::new(AtomicUsize::new(0));
    let idle_calls_clone = Arc::clone(&idle_calls);

    let mut monitor = create_idle_monitor(
        move || is_busy_clone.load(Ordering::SeqCst),
        move || {
            idle_calls_clone.fetch_add(1, Ordering::SeqCst);
        },
    );
    monitor.start();

    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * u64::from(MAX_CONSECUTIVE_IDLE_CHECKS) * 2);
    assert_eq!(idle_calls.load(Ordering::SeqCst), 0);

    // Two idle checks then activity again: consecutive count must reset.
    is_busy.store(false, Ordering::SeqCst);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * u64::from(MAX_CONSECUTIVE_IDLE_CHECKS - 1));
    assert_eq!(monitor.consecutive_idle_checks(), MAX_CONSECUTIVE_IDLE_CHECKS - 1);

    is_busy.store(true, Ordering::SeqCst);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS);
    assert_eq!(monitor.consecutive_idle_checks(), 0);

    is_busy.store(false, Ordering::SeqCst);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * u64::from(MAX_CONSECUTIVE_IDLE_CHECKS - 1));
    assert_eq!(idle_calls.load(Ordering::SeqCst), 0);

    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS);
    assert_eq!(idle_calls.load(Ordering::SeqCst), 1);

    monitor.stop();
}

#[test]
fn does_not_check_anymore_once_stopped() {
    let idle_calls = Arc::new(AtomicUsize::new(0));
    let idle_calls_clone = Arc::clone(&idle_calls);

    let mut monitor = create_idle_monitor(
        || false,
        move || {
            idle_calls_clone.fetch_add(1, Ordering::SeqCst);
        },
    );
    monitor.start();
    monitor.stop();

    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * u64::from(MAX_CONSECUTIVE_IDLE_CHECKS) * 2);
    assert_eq!(idle_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn idle_monitor_respects_connected_clients_and_work_in_progress() {
    assert!(!has_work_in_progress(false, false, false, false));
    assert!(has_work_in_progress(true, false, false, false));
    assert!(has_work_in_progress(false, true, false, false));
    assert!(has_work_in_progress(false, false, true, false));
    assert!(has_work_in_progress(false, false, false, true));

    let server = Arc::new(WebSocketServer::new(false));
    let work_active = Arc::new(AtomicBool::new(false));
    let work_flag = Arc::clone(&work_active);
    let exits = Arc::new(AtomicUsize::new(0));
    let exits_flag = Arc::clone(&exits);

    let mut monitor = start_idle_monitor(
        Arc::clone(&server),
        move || work_flag.load(Ordering::SeqCst),
        move || {
            exits_flag.fetch_add(1, Ordering::SeqCst);
        },
    );

    // Connect a renderer client -> daemon is busy.
    let sink = RecordingClientSink::new();
    let renderer = server
        .on_connection(Some("/?process=renderer"), sink)
        .expect("renderer connects");
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * 10);
    assert_eq!(exits.load(Ordering::SeqCst), 0);

    // Disconnect renderer, but keep background work active -> still busy.
    work_active.store(true, Ordering::SeqCst);
    server.on_disconnect(&renderer);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * 10);
    assert_eq!(exits.load(Ordering::SeqCst), 0);

    // Clear work -> exits exactly once after 3 consecutive checks.
    work_active.store(false, Ordering::SeqCst);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * 2);
    assert_eq!(exits.load(Ordering::SeqCst), 0);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS);
    assert_eq!(exits.load(Ordering::SeqCst), 1);
    monitor.advance_time_ms(IDLE_CHECK_INTERVAL_MS * 5);
    assert_eq!(exits.load(Ordering::SeqCst), 1);
}
