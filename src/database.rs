use crate::config::DatabaseConfig;
use rocksdb::{DB, Options, WriteBatch};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Database {
    pub db: DB,
    pub config: DatabaseConfig,
}

impl Database {
    pub fn new(config: &DatabaseConfig) -> crate::Result<Self> {
        // Create data directory if it doesn't exist
        if !config.data_dir.exists() {
            std::fs::create_dir_all(&config.data_dir)
                .map_err(|e| crate::Error::Database(format!("Failed to create data directory: {}", e)))?;
        }
        
        // Configure RocksDB options
        let mut options = Options::default();
        options.set_max_open_files(config.max_open_files as i32);
        options.set_write_buffer_size(config.write_buffer_size);
        options.set_target_file_size_base(config.write_buffer_size as u64);
        options.set_max_background_jobs(4);
        options.set_bytes_per_sync(1024 * 1024); // 1MB
        options.set_wal_bytes_per_sync(1024 * 1024); // 1MB
        options.set_enable_write_thread_adaptive_yield(true);
        options.set_write_thread_slow_yield_usec(3);
        options.set_write_thread_max_yield_usec(100);
        options.set_max_write_buffer_number(4);
        options.set_min_write_buffer_number_to_merge(2);
        options.set_level_zero_file_num_compaction_trigger(4);
        options.set_level_zero_slowdown_writes_trigger(8);
        options.set_level_zero_stop_writes_trigger(12);
        options.set_max_bytes_for_level_base(256 * 1024 * 1024); // 256MB
        options.set_max_bytes_for_level_multiplier(10.0);
        options.set_target_file_size_multiplier(1.0);
        options.set_num_levels(7);
        options.set_compression_type(rocksdb::DBCompressionType::Lz4);
        options.set_bottommost_compression_type(rocksdb::DBCompressionType::Zstd);
        
        // Open database
        let db = DB::open(&options, &config.data_dir)
            .map_err(|e| crate::Error::Database(format!("Failed to open database: {}", e)))?;
        
        Ok(Self {
            db,
            config: config.clone(),
        })
    }
    
    pub fn put<K: AsRef<[u8]>, V: AsRef<[u8]>>(&self, key: K, value: V) -> crate::Result<()> {
        self.db.put(key, value)
            .map_err(|e| crate::Error::Database(format!("Failed to put key: {}", e)))?;
        Ok(())
    }
    
    pub fn get<K: AsRef<[u8]>>(&self, key: K) -> crate::Result<Option<Vec<u8>>> {
        self.db.get(key)
            .map_err(|e| crate::Error::Database(format!("Failed to get key: {}", e)))
    }
    
    pub fn delete<K: AsRef<[u8]>>(&self, key: K) -> crate::Result<()> {
        self.db.delete(key)
            .map_err(|e| crate::Error::Database(format!("Failed to delete key: {}", e)))?;
        Ok(())
    }
    
    pub fn exists<K: AsRef<[u8]>>(&self, key: K) -> crate::Result<bool> {
        self.db.get(key)
            .map_err(|e| crate::Error::Database(format!("Failed to check key existence: {}", e)))
            .map(|result| result.is_some())
    }
    
    pub fn write_batch(&self) -> WriteBatch {
        WriteBatch::default()
    }
    
    pub fn write(&self, batch: WriteBatch) -> crate::Result<()> {
        self.db.write(batch)
            .map_err(|e| crate::Error::Database(format!("Failed to write batch: {}", e)))?;
        Ok(())
    }
    
    pub fn compact_range<K: AsRef<[u8]>, V: AsRef<[u8]>>(&self, from: Option<K>, to: Option<V>) -> crate::Result<()> {
        self.db.compact_range(from, to);
        Ok(())
    }
    
    pub fn flush(&self) -> crate::Result<()> {
        self.db.flush()
            .map_err(|e| crate::Error::Database(format!("Failed to flush database: {}", e)))?;
        Ok(())
    }
    
    pub fn get_property_int(&self, property: &str) -> crate::Result<Option<u64>> {
        self.db.property_int_value(property)
            .map_err(|e| crate::Error::Database(format!("Failed to get property {}: {}", property, e)))
    }
    
    pub fn get_property_string(&self, property: &str) -> crate::Result<Option<String>> {
        self.db.property_value(property)
            .map_err(|e| crate::Error::Database(format!("Failed to get property {}: {}", property, e)))
    }
    
    pub fn get_approximate_sizes(&self, ranges: &[rocksdb::Range]) -> crate::Result<Vec<u64>> {
        self.db.get_approximate_sizes(ranges)
            .map_err(|e| crate::Error::Database(format!("Failed to get approximate sizes: {}", e)))
    }
    
    pub fn get_statistics(&self) -> crate::Result<DatabaseStats> {
        let stats = DatabaseStats {
            total_sst_files_size: self.get_property_int("rocksdb.total-sst-files-size")?.unwrap_or(0),
            num_files_at_level0: self.get_property_int("rocksdb.num-files-at-level0")?.unwrap_or(0),
            num_files_at_level1: self.get_property_int("rocksdb.num-files-at-level1")?.unwrap_or(0),
            num_files_at_level2: self.get_property_int("rocksdb.num-files-at-level2")?.unwrap_or(0),
            num_files_at_level3: self.get_property_int("rocksdb.num-files-at-level3")?.unwrap_or(0),
            num_files_at_level4: self.get_property_int("rocksdb.num-files-at-level4")?.unwrap_or(0),
            num_files_at_level5: self.get_property_int("rocksdb.num-files-at-level5")?.unwrap_or(0),
            num_files_at_level6: self.get_property_int("rocksdb.num-files-at-level6")?.unwrap_or(0),
            pending_compaction_bytes: self.get_property_int("rocksdb.estimate-pending-compaction-bytes")?.unwrap_or(0),
            is_write_stopped: self.get_property_int("rocksdb.is-write-stopped")?.unwrap_or(0) > 0,
            actual_delayed_write_rate: self.get_property_int("rocksdb.actual-delayed-write-rate")?.unwrap_or(0),
            block_cache_usage: self.get_property_int("rocksdb.block-cache-usage")?.unwrap_or(0),
            block_cache_pinned_usage: self.get_property_int("rocksdb.block-cache-pinned-usage")?.unwrap_or(0),
        };
        
        Ok(stats)
    }
    
    pub fn close(self) -> crate::Result<()> {
        // RocksDB will be closed automatically when dropped
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct DatabaseStats {
    pub total_sst_files_size: u64,
    pub num_files_at_level0: u64,
    pub num_files_at_level1: u64,
    pub num_files_at_level2: u64,
    pub num_files_at_level3: u64,
    pub num_files_at_level4: u64,
    pub num_files_at_level5: u64,
    pub num_files_at_level6: u64,
    pub pending_compaction_bytes: u64,
    pub is_write_stopped: bool,
    pub actual_delayed_write_rate: u64,
    pub block_cache_usage: u64,
    pub block_cache_pinned_usage: u64,
}

impl DatabaseStats {
    pub fn get_total_files(&self) -> u64 {
        self.num_files_at_level0 + self.num_files_at_level1 + self.num_files_at_level2 +
        self.num_files_at_level3 + self.num_files_at_level4 + self.num_files_at_level5 +
        self.num_files_at_level6
    }
    
    pub fn get_total_size_mb(&self) -> u64 {
        self.total_sst_files_size / (1024 * 1024)
    }
    
    pub fn get_pending_compaction_mb(&self) -> u64 {
        self.pending_compaction_bytes / (1024 * 1024)
    }
} 