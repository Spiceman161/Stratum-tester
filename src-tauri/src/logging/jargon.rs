/// Russian mining jargon formatter
///
/// Converts technical events into user-friendly Russian mining slang
use crate::models::{DisconnectType, EventType};

/// Sanitize untrusted log input to prevent log injection
///
/// Removes control characters except newlines and tabs.
/// This prevents malicious pool servers from injecting escape sequences
/// or control characters into log files.
///
/// # Arguments
/// * `input` - Untrusted string from external source (pool message, job ID, error message)
///
/// # Returns
/// Sanitized string safe for logging
fn sanitize_log_input(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

/// Format an event with Russian mining jargon
///
/// # Arguments
/// * `event_type` - The event type to format
///
/// # Returns
/// Formatted Russian jargon string
///
/// # Examples
/// ```no_run
/// let msg = format_event(&EventType::Connected);
/// // Returns: "✅ Ворки залогинились на пул, готовы к работе"
/// ```
pub fn format_event(event_type: &EventType) -> String {
    match event_type {
        EventType::Connected => "✅ Ворки залогинились на пул, готовы к работе".to_string(),

        EventType::Disconnected { classification } => match classification {
            DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
                let minutes = idle_duration_sec / 60;
                format!(
                    "⏰ Пул кикнул за бездельничество (простой {} мин), это норма для тестера",
                    minutes
                )
            }
            DisconnectType::NetworkError {
                error_message,
                error_code,
            } => {
                let safe_message = sanitize_log_input(error_message);
                if let Some(code) = error_code {
                    format!("🔴 Облом с подключением: {} (код: {})", safe_message, code)
                } else {
                    format!("🔴 Облом с подключением: {}", safe_message)
                }
            }
            DisconnectType::PoolRequested { wait_time_sec, .. } => {
                format!(
                    "🔵 Пул попросил переподключиться (ждем {} сек)",
                    wait_time_sec
                )
            }
            DisconnectType::Unknown => "❓ Отвалились от пула по неизвестной причине".to_string(),
        },

        EventType::Reconnecting => "🔄 Переподключаемся к пулу...".to_string(),

        EventType::JobReceived { job_id } => {
            let safe_job_id = sanitize_log_input(job_id);
            format!("📦 Получили задание от пула (job: {})", safe_job_id)
        }

        EventType::AuthSuccess => "🔑 Авторизация успешна, ворки залогинены".to_string(),

        EventType::AuthFailed => "🚫 Авторизация провалилась, пул не принял ворки".to_string(),

        EventType::PoolMessage { message } => {
            let safe_message = sanitize_log_input(message);
            format!("💬 Сообщение от пула: {}", safe_message)
        }

        EventType::PoolRequestedReconnect {
            new_host,
            new_port,
            wait_time_sec,
        } => {
            let safe_host = new_host.as_ref().map(|h| sanitize_log_input(h));
            match (safe_host, new_port) {
                (Some(host), Some(port)) => {
                    format!(
                        "🔵 Пул попросил переподключиться к {}:{} (ждем {} сек)",
                        host, port, wait_time_sec
                    )
                }
                (Some(host), None) => {
                    format!(
                        "🔵 Пул попросил переподключиться к {} (ждем {} сек)",
                        host, wait_time_sec
                    )
                }
                (None, Some(port)) => {
                    format!(
                        "🔵 Пул попросил переподключиться на порт {} (ждем {} сек)",
                        port, wait_time_sec
                    )
                }
                (None, None) => {
                    format!(
                        "🔵 Пул попросил переподключиться (ждем {} сек)",
                        wait_time_sec
                    )
                }
            }
        }

        EventType::Error => "❌ Ошибка в работе теста".to_string(),
    }
}

/// Format milestone events (60s, 300s, 900s)
///
/// # Arguments
/// * `measurement_count` - Number of measurements collected
///
/// # Returns
/// Some(message) if this is a milestone, None otherwise
///
/// # Milestones
/// - 60 measurements (1 minute): "📊 Минута работы, собрали 60 замеров"
/// - 300 measurements (5 minutes): "📊 5 минут теста, собрали 300 замеров"
/// - 900 measurements (15 minutes): "📊 15 минут теста, собрали 900 замеров"
/// - 1800 measurements (30 minutes): "📊 Полчаса работы, собрали 1800 замеров"
/// - 3600 measurements (1 hour): "📊 Час работы, собрали 3600 замеров"
///
/// # Example
/// ```no_run
/// if let Some(msg) = format_milestone(300) {
///     println!("{}", msg); // "📊 5 минут теста, собрали 300 замеров"
/// }
/// ```
pub fn format_milestone(measurement_count: u32) -> Option<String> {
    match measurement_count {
        60 => Some("📊 Минута работы, собрали 60 замеров".to_string()),
        300 => Some("📊 5 минут теста, собрали 300 замеров".to_string()),
        600 => Some("📊 10 минут теста, собрали 600 замеров".to_string()),
        900 => Some("📊 15 минут теста, собрали 900 замеров".to_string()),
        1800 => Some("📊 Полчаса работы, собрали 1800 замеров".to_string()),
        3600 => Some("📊 Час работы, собрали 3600 замеров".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== EventType::Connected ==========
    #[test]
    fn test_format_connected() {
        let msg = format_event(&EventType::Connected);
        assert!(msg.contains("Ворки залогинились"));
        assert!(msg.contains("✅"));
    }

    // ========== EventType::Disconnected::PoolIdleTimeout ==========
    #[test]
    fn test_format_idle_timeout() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 600,
            },
        });
        assert!(msg.contains("кикнул"));
        assert!(msg.contains("10 мин"));
        assert!(msg.contains("⏰"));
    }

    #[test]
    fn test_format_idle_timeout_one_minute() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 60,
            },
        });
        assert!(msg.contains("1 мин"));
    }

    #[test]
    fn test_format_idle_timeout_large_duration() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 3600,
            },
        });
        assert!(msg.contains("60 мин"));
    }

    #[test]
    fn test_format_idle_timeout_shows_norm_message() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 480,
            },
        });
        assert!(msg.contains("норма"));
        assert!(msg.contains("тестера"));
    }

    // ========== EventType::Disconnected::NetworkError ==========
    #[test]
    fn test_format_network_error() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::NetworkError {
                error_code: Some(104),
                error_message: "Connection reset".to_string(),
            },
        });
        assert!(msg.contains("Облом"));
        assert!(msg.contains("104"));
        assert!(msg.contains("🔴"));
    }

    #[test]
    fn test_format_network_error_without_code() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::NetworkError {
                error_code: None,
                error_message: "Connection timeout".to_string(),
            },
        });
        assert!(msg.contains("Облом"));
        assert!(msg.contains("Connection timeout"));
        assert!(!msg.contains("код"));
    }

    #[test]
    fn test_format_network_error_various_codes() {
        let codes = vec![
            (54, "Connection reset"),
            (104, "Connection reset by peer"),
            (110, "Connection timed out"),
            (111, "Connection refused"),
        ];

        for (code, msg_text) in codes {
            let msg = format_event(&EventType::Disconnected {
                classification: DisconnectType::NetworkError {
                    error_code: Some(code),
                    error_message: msg_text.to_string(),
                },
            });
            assert!(msg.contains(&code.to_string()));
            assert!(msg.contains(msg_text));
        }
    }

    // ========== EventType::Disconnected::PoolRequested ==========
    #[test]
    fn test_format_pool_requested() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolRequested {
                new_host: Some("pool2.example.com".to_string()),
                new_port: Some(3334),
                wait_time_sec: 30,
            },
        });
        assert!(msg.contains("переподключиться"));
        assert!(msg.contains("30 сек"));
        assert!(msg.contains("🔵"));
    }

    #[test]
    fn test_format_pool_requested_wait_time_zero() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::PoolRequested {
                new_host: None,
                new_port: None,
                wait_time_sec: 0,
            },
        });
        assert!(msg.contains("0 сек"));
    }

    #[test]
    fn test_format_pool_requested_various_wait_times() {
        let wait_times = vec![10, 30, 60, 120, 300];

        for wait_time in wait_times {
            let msg = format_event(&EventType::Disconnected {
                classification: DisconnectType::PoolRequested {
                    new_host: None,
                    new_port: None,
                    wait_time_sec: wait_time,
                },
            });
            assert!(msg.contains(&wait_time.to_string()));
        }
    }

    // ========== EventType::Disconnected::Unknown ==========
    #[test]
    fn test_format_disconnect_unknown() {
        let msg = format_event(&EventType::Disconnected {
            classification: DisconnectType::Unknown,
        });
        assert!(msg.contains("неизвестной причине"));
        assert!(msg.contains("❓"));
    }

    // ========== EventType::Reconnecting ==========
    #[test]
    fn test_format_reconnecting() {
        let msg = format_event(&EventType::Reconnecting);
        assert!(msg.contains("Переподключаемся"));
        assert!(msg.contains("🔄"));
    }

    // ========== EventType::JobReceived ==========
    #[test]
    fn test_format_job_received() {
        let msg = format_event(&EventType::JobReceived {
            job_id: "abc123def".to_string(),
        });
        assert!(msg.contains("Получили задание"));
        assert!(msg.contains("abc123def"));
        assert!(msg.contains("📦"));
    }

    #[test]
    fn test_format_job_received_empty_id() {
        let msg = format_event(&EventType::JobReceived {
            job_id: "".to_string(),
        });
        assert!(msg.contains("Получили задание"));
    }

    #[test]
    fn test_format_job_received_long_id() {
        let long_id = "a".repeat(256);
        let msg = format_event(&EventType::JobReceived {
            job_id: long_id.clone(),
        });
        assert!(msg.contains(&long_id));
    }

    // ========== EventType::AuthSuccess ==========
    #[test]
    fn test_format_auth_success() {
        let msg = format_event(&EventType::AuthSuccess);
        assert!(msg.contains("Авторизация успешна"));
        assert!(msg.contains("залогинены"));
        assert!(msg.contains("🔑"));
    }

    // ========== EventType::AuthFailed ==========
    #[test]
    fn test_format_auth_failed() {
        let msg = format_event(&EventType::AuthFailed);
        assert!(msg.contains("Авторизация провалилась"));
        assert!(msg.contains("не принял"));
        assert!(msg.contains("🚫"));
    }

    // ========== EventType::PoolMessage ==========
    #[test]
    fn test_format_pool_message() {
        let msg = format_event(&EventType::PoolMessage {
            message: "Pool maintenance".to_string(),
        });
        assert!(msg.contains("Сообщение от пула"));
        assert!(msg.contains("Pool maintenance"));
        assert!(msg.contains("💬"));
    }

    #[test]
    fn test_format_pool_message_empty() {
        let msg = format_event(&EventType::PoolMessage {
            message: "".to_string(),
        });
        assert!(msg.contains("Сообщение от пула"));
    }

    #[test]
    fn test_format_pool_message_russian() {
        let msg = format_event(&EventType::PoolMessage {
            message: "Проводится техническое обслуживание".to_string(),
        });
        assert!(msg.contains("Проводится техническое обслуживание"));
    }

    #[test]
    fn test_format_pool_message_long() {
        let long_msg = "Important notice: ".to_string() + &"x".repeat(500);
        let msg = format_event(&EventType::PoolMessage {
            message: long_msg.clone(),
        });
        assert!(msg.contains(&long_msg));
    }

    // ========== EventType::Error ==========
    #[test]
    fn test_format_error() {
        let msg = format_event(&EventType::Error);
        assert!(msg.contains("Ошибка"));
        assert!(msg.contains("❌"));
    }

    // ========== Milestones Tests ==========
    #[test]
    fn test_format_milestones() {
        assert_eq!(
            format_milestone(60),
            Some("📊 Минута работы, собрали 60 замеров".to_string())
        );
        assert_eq!(
            format_milestone(300),
            Some("📊 5 минут теста, собрали 300 замеров".to_string())
        );
        assert_eq!(format_milestone(100), None); // Not a milestone
    }

    #[test]
    fn test_format_milestone_60_seconds() {
        let msg = format_milestone(60).expect("Should return milestone");
        assert!(msg.contains("Минута работы"));
        assert!(msg.contains("60 замеров"));
    }

    #[test]
    fn test_format_milestone_300_seconds() {
        let msg = format_milestone(300).expect("Should return milestone");
        assert!(msg.contains("5 минут"));
        assert!(msg.contains("300 замеров"));
    }

    #[test]
    fn test_format_milestone_600_seconds() {
        let msg = format_milestone(600).expect("Should return milestone");
        assert!(msg.contains("10 минут"));
        assert!(msg.contains("600 замеров"));
    }

    #[test]
    fn test_format_milestone_900_seconds() {
        let msg = format_milestone(900).expect("Should return milestone");
        assert!(msg.contains("15 минут"));
        assert!(msg.contains("900 замеров"));
    }

    #[test]
    fn test_format_milestone_1800_seconds() {
        let msg = format_milestone(1800).expect("Should return milestone");
        assert!(msg.contains("Полчаса"));
        assert!(msg.contains("1800 замеров"));
    }

    #[test]
    fn test_format_milestone_3600_seconds() {
        let msg = format_milestone(3600).expect("Should return milestone");
        assert!(msg.contains("Час"));
        assert!(msg.contains("3600 замеров"));
    }

    #[test]
    fn test_format_non_milestone_values() {
        let non_milestones = vec![1, 10, 59, 100, 200, 400, 500, 700, 800, 1000, 2000, 5000];

        for count in non_milestones {
            assert_eq!(
                format_milestone(count),
                None,
                "Should return None for non-milestone value: {}",
                count
            );
        }
    }

    #[test]
    fn test_format_milestone_emoji() {
        for count in &[60, 300, 600, 900, 1800, 3600] {
            let msg = format_milestone(*count).expect("Should have milestone");
            assert!(msg.contains("📊"), "Milestone should contain emoji");
        }
    }

    #[test]
    fn test_all_event_types_have_emoji() {
        let events = vec![
            EventType::Connected,
            EventType::Reconnecting,
            EventType::AuthSuccess,
            EventType::AuthFailed,
            EventType::Error,
            EventType::JobReceived {
                job_id: "test".to_string(),
            },
            EventType::PoolMessage {
                message: "test".to_string(),
            },
            EventType::Disconnected {
                classification: DisconnectType::NetworkError {
                    error_code: None,
                    error_message: "test".to_string(),
                },
            },
            EventType::Disconnected {
                classification: DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: 100,
                },
            },
            EventType::Disconnected {
                classification: DisconnectType::PoolRequested {
                    new_host: None,
                    new_port: None,
                    wait_time_sec: 10,
                },
            },
            EventType::Disconnected {
                classification: DisconnectType::Unknown,
            },
        ];

        let emojis = vec![
            "✅", "🔴", "⏰", "🔵", "❓", "🔄", "📦", "🔑", "🚫", "💬", "❌",
        ];

        for event in events {
            let msg = format_event(&event);
            let has_emoji = emojis.iter().any(|e| msg.contains(e));
            assert!(has_emoji, "Event message should contain an emoji: {}", msg);
        }
    }

    #[test]
    fn test_disconnect_type_pool_idle_timeout_formatting() {
        for minutes in &[1, 5, 10, 30, 60] {
            let msg = format_event(&EventType::Disconnected {
                classification: DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: minutes * 60,
                },
            });
            assert!(msg.contains(&minutes.to_string()));
        }
    }

    // ========== EventType::PoolRequestedReconnect Tests ==========

    #[test]
    fn test_format_pool_requested_reconnect_full_params() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: Some("pool2.example.com".to_string()),
            new_port: Some(3334),
            wait_time_sec: 30,
        });
        assert!(msg.contains("Пул попросил переподключиться"));
        assert!(msg.contains("pool2.example.com"));
        assert!(msg.contains("3334"));
        assert!(msg.contains("30 сек"));
        assert!(msg.contains("🔵"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_host_only() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: Some("backup.pool.com".to_string()),
            new_port: None,
            wait_time_sec: 15,
        });
        assert!(msg.contains("backup.pool.com"));
        assert!(!msg.contains(":"));
        assert!(msg.contains("15 сек"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_port_only() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: Some(4444),
            wait_time_sec: 20,
        });
        assert!(msg.contains("порт 4444"));
        assert!(msg.contains("20 сек"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_no_host_or_port() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 10,
        });
        assert!(msg.contains("Пул попросил переподключиться"));
        assert!(msg.contains("10 сек"));
        assert!(!msg.contains(":"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_zero_wait_time() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 0,
        });
        assert!(msg.contains("0 сек"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_large_wait_time() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 3600,
        });
        assert!(msg.contains("3600 сек"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_sanitization() {
        // Test that control characters in hostname are sanitized
        let malicious_host = "evil.pool\x1b[31m.com";
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: Some(malicious_host.to_string()),
            new_port: Some(3333),
            wait_time_sec: 10,
        });
        // Should not contain escape sequence
        assert!(!msg.contains("\x1b"));
        assert!(msg.contains("evil.pool"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_various_wait_times() {
        let wait_times = vec![5, 10, 15, 30, 60, 120, 300];

        for wait_time in wait_times {
            let msg = format_event(&EventType::PoolRequestedReconnect {
                new_host: None,
                new_port: None,
                wait_time_sec: wait_time,
            });
            assert!(msg.contains(&wait_time.to_string()));
            assert!(msg.contains("сек"));
        }
    }

    #[test]
    fn test_format_pool_requested_reconnect_emoji_present() {
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 10,
        });
        assert!(msg.contains("🔵"));
    }

    #[test]
    fn test_format_pool_requested_reconnect_long_hostname() {
        let long_host = "very.long.subdomain.pool.example.com";
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: Some(long_host.to_string()),
            new_port: Some(3333),
            wait_time_sec: 10,
        });
        assert!(msg.contains(long_host));
    }

    #[test]
    fn test_format_pool_requested_reconnect_special_characters() {
        let host_with_dash = "pool-backup.example.com";
        let msg = format_event(&EventType::PoolRequestedReconnect {
            new_host: Some(host_with_dash.to_string()),
            new_port: Some(3333),
            wait_time_sec: 10,
        });
        assert!(msg.contains(host_with_dash));
    }
}
