/// Comprehensive unit tests for Stratum V1 client
///
/// Based on PRD Section 3.1 - Stratum V1 Protocol Implementation
#[cfg(test)]
mod tests {
    use super::super::v1::*;
    use super::super::StratumClient;
    use crate::models::{ConnectionConfig, ProtocolVersion};

    // ============================================================================
    // StratumV1Client Creation and Initialization Tests
    // ============================================================================

    #[test]
    fn test_stratum_v1_client_new() {
        // Test basic client creation
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config.clone());

        assert_eq!(client.config.pool_address, "stratum.example.com");
        assert_eq!(client.config.port, 3333);
        assert_eq!(client.config.worker, "test.worker");
        assert!(!client.is_connected(), "New client should not be connected");
    }

    #[test]
    fn test_stratum_v1_client_request_id_increment() {
        // Test that request IDs increment properly
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);

        // Request IDs should start at 1 and increment
        let id1 = client.next_id();
        let id2 = client.next_id();

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
    }

    // ============================================================================
    // StratumV1Client Connection Tests
    // ============================================================================

    #[tokio::test]
    async fn test_stratum_v1_client_is_connected_false() {
        // Test is_connected returns false for new client
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert!(!client.is_connected(), "New client should not be connected");
    }

    #[tokio::test]
    async fn test_stratum_v1_client_connect_invalid_address() {
        // Test connection failure to invalid address
        let config = ConnectionConfig {
            pool_address: "invalid-pool-that-does-not-exist-999.com".to_string(),
            port: 9999,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut client = StratumV1Client::new(config);
        let result = client.connect().await;

        assert!(result.is_err(), "Should fail to connect to invalid address");
    }

    #[tokio::test]
    async fn test_stratum_v1_client_disconnect() {
        // Test disconnect functionality
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut client = StratumV1Client::new(config);

        // Disconnect should succeed even when not connected
        let result = client.disconnect().await;
        assert!(result.is_ok(), "Disconnect should always succeed");
        assert!(
            !client.is_connected(),
            "Should not be connected after disconnect"
        );
    }

    #[tokio::test]
    async fn test_stratum_v1_client_authorize_not_connected() {
        // Test authorize without connection
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut client = StratumV1Client::new(config);
        let result = client.authorize("test.worker", "x").await;

        assert!(
            result.is_err(),
            "Should fail to authorize without connection"
        );
    }

    // ============================================================================
    // StratumV1Client Latency Measurement Tests
    // ============================================================================

    #[tokio::test]
    async fn test_stratum_v1_client_measure_latency_not_connected() {
        // Test latency measurement fails when not connected
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut client = StratumV1Client::new(config);
        let result = client.measure_latency().await;

        assert!(
            result.is_err(),
            "Should fail to measure latency when not connected"
        );
    }

    // ============================================================================
    // StratumV1 Protocol Message Tests
    // ============================================================================

    #[test]
    fn test_stratum_v1_request_id_format() {
        // Test that request IDs are generated as u64
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);

        for _ in 0..10 {
            let id = client.next_id();
            assert!(id > 0, "Request IDs should be positive");
        }
    }

    // ============================================================================
    // StratumV1 Error Handling Tests
    // ============================================================================

    #[tokio::test]
    async fn test_stratum_v1_client_config_cloned() {
        // Test that config is properly cloned
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let original_address = config.pool_address.clone();
        let client = StratumV1Client::new(config);

        assert_eq!(client.config.pool_address, original_address);
    }

    #[test]
    fn test_stratum_v1_client_with_different_protocols() {
        // Test client creation with protocol version in config
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.protocol, ProtocolVersion::StratumV1);
    }

    // ============================================================================
    // StratumV1Client Worker and Password Tests
    // ============================================================================

    #[test]
    fn test_stratum_v1_client_worker_name() {
        // Test that worker name is properly stored
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "miner1.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.worker, "miner1.worker1");
    }

    #[test]
    fn test_stratum_v1_client_password() {
        // Test that password is properly stored
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "custom_password".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.password, "custom_password");
    }

    // ============================================================================
    // StratumV1Client Port Configuration Tests
    // ============================================================================

    #[test]
    fn test_stratum_v1_client_standard_port() {
        // Test with standard Stratum V1 port
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.port, 3333);
    }

    #[test]
    fn test_stratum_v1_client_custom_port() {
        // Test with custom port
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 9999,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.port, 9999);
    }

    // ============================================================================
    // StratumV1 Trait Implementation Tests
    // ============================================================================

    #[test]
    fn test_stratum_v1_client_implements_trait() {
        // Test that StratumV1Client implements StratumClient trait
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);

        // Should be able to call trait methods
        assert!(!client.is_connected());
    }

    // ============================================================================
    // StratumV1 Edge Cases
    // ============================================================================

    #[test]
    fn test_stratum_v1_client_empty_worker_name() {
        // Test client with empty worker name (invalid but should store)
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.worker, "");
    }

    #[test]
    fn test_stratum_v1_client_long_worker_name() {
        // Test client with long worker name
        let long_worker = "a".repeat(128);
        let config = ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: long_worker.clone(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.worker, long_worker);
    }

    #[tokio::test]
    async fn test_stratum_v1_client_localhost() {
        // Test client configuration with localhost
        let config = ConnectionConfig {
            pool_address: "127.0.0.1".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut client = StratumV1Client::new(config);

        // Connection will fail (no pool listening), but should attempt
        let result = client.connect().await;
        assert!(result.is_err(), "Should fail if no pool is listening");
    }

    #[test]
    fn test_stratum_v1_client_ipv6_address() {
        // Test client with IPv6 address
        let config = ConnectionConfig {
            pool_address: "::1".to_string(), // IPv6 localhost
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let client = StratumV1Client::new(config);
        assert_eq!(client.config.pool_address, "::1");
    }
}
