use chrono::{Duration, Utc};
use stratum_tester_lib::models::*;

fn create_sample_report() -> TestReport {
    TestReport {
        session_id: uuid::Uuid::new_v4(),
        config: ConnectionConfig {
            pool_address: "stratum.slushpool.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 3600,
        },
        start_time: Utc::now() - Duration::hours(1),
        end_time: Utc::now(),
        icmp_min_ms: 42.0,
        icmp_avg_ms: 67.0,
        icmp_max_ms: 156.0,
        stratum_min_ms: 48.0,
        stratum_avg_ms: 73.0,
        stratum_max_ms: 198.0,
        jitter_ms: 12.0,
        packet_loss_percent: 0.2,
        uptime_percent: 99.7,
        total_jobs_received: 3847,
        disconnect_stats: DisconnectStats {
            network_errors: 0,
            pool_idle_timeouts: 2,
            pool_requested: 0,
            total: 2,
        },
        disconnect_log: vec![],
        server_assessment: None,
        network_rating: Rating::Good,
        stability_rating: Rating::Good,
        overall_rating: Rating::Good,
        overall_score: 78,
        jobs_per_minute: 0.0,
        latency_history: vec![],
    }
}

fn main() {
    let report = create_sample_report();
    let html = stratum_tester_lib::report::html::generate_html_test(&report);
    println!("{}", &html[0..500]);
}
