use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub total_transactions: u64,
    pub active_validators: u32,
    pub total_staked: u64,
    pub average_block_time: f64,
    pub network_uptime: f64,
    pub bridge_transfers: u64,
    pub governance_proposals: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorPerformance {
    pub address: crate::Address,
    pub uptime: f64,
    pub blocks_produced: u64,
    pub commission_earned: u64,
    pub total_delegated: u64,
}

#[derive(Debug, Clone)]
pub struct MetricsServer {
    pub metrics: Arc<RwLock<NetworkMetrics>>,
    pub validator_performance: Arc<RwLock<Vec<ValidatorPerformance>>>,
    pub is_running: Arc<RwLock<bool>>,
}

impl MetricsServer {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(NetworkMetrics {
                total_transactions: 0,
                active_validators: 0,
                total_staked: 0,
                average_block_time: 0.0,
                network_uptime: 0.0,
                bridge_transfers: 0,
                governance_proposals: 0,
            })),
            validator_performance: Arc::new(RwLock::new(Vec::new())),
            is_running: Arc::new(RwLock::new(false)),
        }
    }
    
    pub async fn start(&self) -> crate::Result<()> {
        tracing::info!("Starting metrics server");
        
        {
            let mut is_running = self.is_running.write().await;
            *is_running = true;
        }
        
        // Start metrics collection loop
        let server = self.clone();
        tokio::spawn(async move {
            if let Err(e) = server.collect_metrics().await {
                tracing::error!("Metrics collection error: {}", e);
            }
        });
        
        tracing::info!("Metrics server started successfully");
        Ok(())
    }
    
    pub async fn stop(&self) -> crate::Result<()> {
        tracing::info!("Stopping metrics server");
        
        {
            let mut is_running = self.is_running.write().await;
            *is_running = false;
        }
        
        tracing::info!("Metrics server stopped successfully");
        Ok(())
    }
    
    pub async fn collect_metrics(&self) -> crate::Result<()> {
        tracing::info!("Starting metrics collection");
        
        loop {
            {
                let is_running = self.is_running.read().await;
                if !*is_running {
                    break;
                }
            }
            
            // Update metrics
            self.update_metrics().await?;
            
            // Sleep for collection interval
            tokio::time::sleep(tokio::time::Duration::from_secs(15)).await;
        }
        
        Ok(())
    }
    
    async fn update_metrics(&self) -> crate::Result<()> {
        // In a real implementation, this would collect actual metrics from the network
        // For now, we'll just simulate metric updates
        
        let mut metrics = self.metrics.write().await;
        
        // Simulate metric updates
        metrics.total_transactions += rand::random::<u64>() % 10;
        metrics.active_validators = rand::random::<u32>() % 25;
        metrics.total_staked += rand::random::<u64>() % 1000;
        metrics.average_block_time = 2.0 + (rand::random::<f64>() - 0.5) * 0.5;
        metrics.network_uptime = 0.99 + (rand::random::<f64>() - 0.5) * 0.01;
        metrics.bridge_transfers += rand::random::<u64>() % 5;
        metrics.governance_proposals += rand::random::<u64>() % 2;
        
        Ok(())
    }
    
    pub async fn get_metrics(&self) -> NetworkMetrics {
        let metrics = self.metrics.read().await;
        metrics.clone()
    }
    
    pub async fn update_validator_performance(&self, performance: Vec<ValidatorPerformance>) {
        let mut validator_performance = self.validator_performance.write().await;
        *validator_performance = performance;
    }
    
    pub async fn get_validator_performance(&self) -> Vec<ValidatorPerformance> {
        let performance = self.validator_performance.read().await;
        performance.clone()
    }
    
    pub async fn record_transaction(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.total_transactions += 1;
    }
    
    pub async fn record_block(&self, block_time: f64) {
        let mut metrics = self.metrics.write().await;
        // Update average block time using exponential moving average
        metrics.average_block_time = metrics.average_block_time * 0.9 + block_time * 0.1;
    }
    
    pub async fn record_bridge_transfer(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.bridge_transfers += 1;
    }
    
    pub async fn record_governance_proposal(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.governance_proposals += 1;
    }
    
    pub async fn update_validator_count(&self, count: u32) {
        let mut metrics = self.metrics.write().await;
        metrics.active_validators = count;
    }
    
    pub async fn update_total_staked(&self, amount: u64) {
        let mut metrics = self.metrics.write().await;
        metrics.total_staked = amount;
    }
    
    pub async fn update_network_uptime(&self, uptime: f64) {
        let mut metrics = self.metrics.write().await;
        metrics.network_uptime = uptime;
    }
}

impl Clone for MetricsServer {
    fn clone(&self) -> Self {
        Self {
            metrics: self.metrics.clone(),
            validator_performance: self.validator_performance.clone(),
            is_running: self.is_running.clone(),
        }
    }
}

// Prometheus metrics
pub mod prometheus {
    use super::*;
    use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
    use std::sync::Arc;
    
    #[derive(Debug, Clone)]
    pub struct PrometheusMetrics {
        pub handle: PrometheusHandle,
    }
    
    impl PrometheusMetrics {
        pub fn new() -> crate::Result<Self> {
            let builder = PrometheusBuilder::new();
            let handle = builder
                .install_recorder()
                .map_err(|e| crate::Error::Metrics(format!("Failed to install prometheus recorder: {}", e)))?;
            
            Ok(Self { handle })
        }
        
        pub fn get_metrics(&self) -> String {
            self.handle.render()
        }
        
        pub fn record_counter(&self, name: &str, value: u64) {
            metrics::counter!(name, value);
        }
        
        pub fn record_gauge(&self, name: &str, value: f64) {
            metrics::gauge!(name, value);
        }
        
        pub fn record_histogram(&self, name: &str, value: f64) {
            metrics::histogram!(name, value);
        }
    }
} 