# Beaver Network

A high-performance, Byzantine Fault Tolerant blockchain designed specifically for the Beaver Token ecosystem. Built with Rust for maximum performance, security, and reliability.

## Features

- **BFT Consensus**: Byzantine Fault Tolerant consensus with instant finality
- **High Performance**: 10,000+ TPS with 2-second block times
- **Cross-Chain Bridge**: Seamless interoperability with other blockchains
- **On-Chain Governance**: Decentralized governance with proposal and voting system
- **Staking & Delegation**: Token staking with validator delegation
- **REST API**: Comprehensive API for network interaction
- **Monitoring**: Built-in metrics and monitoring capabilities

## Architecture

### Core Components

- **Consensus Engine**: BFT consensus with 21 active validators
- **Token Manager**: BEAVER token implementation with ERC-20 compatibility
- **Staking Engine**: Token staking and validator delegation
- **Governance Engine**: On-chain governance with proposals and voting
- **Bridge Engine**: Cross-chain transfer functionality
- **Network Node**: P2P networking and peer discovery
- **Database**: RocksDB for persistent storage
- **Cache Layer**: Redis for high-performance data caching
- **API Server**: REST API for external interactions

### Network Specifications

- **Block Time**: 2 seconds
- **Block Size**: 8MB maximum
- **Transaction Throughput**: 10,000+ TPS
- **Validator Count**: 21 active + 100 backup
- **Consensus**: BFT with instant finality
- **Native Token**: BEAVER

## Quick Start

### Prerequisites

- Rust 1.75 or later
- Cargo
- Git
- Redis 6.0 or later

### Installation

1. Install Redis:
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install redis-server

# Configure Redis
sudo nano /etc/redis/redis.conf

# Set the following configurations:
# maxmemory 1gb
# maxmemory-policy allkeys-lru
# appendonly yes

# Start Redis service
sudo systemctl start redis-server
sudo systemctl enable redis-server
```

2. Clone the repository:
```bash
git clone https://github.com/beaver-token/beaver-network.git
cd beaver-network
```

2. Build the project:
```bash
cargo build --release
```

3. Run the network:
```bash
# Development mode
cargo run -- --dev

# Validator mode
cargo run -- --validator

# With custom config
cargo run -- --config config.toml
```

### Configuration

Create a `config.toml` file in the project root:

```toml
[network]
chain_id = "beaver-mainnet-1"
listen_addr = "0.0.0.0:26656"
block_time = 2
max_block_size = 8388608
validator_count = 21
backup_validator_count = 100

[consensus]
consensus_type = "bft"
min_validator_stake = 1000000
block_timeout = 10
max_block_time = 5
finality_threshold = 14

[database]
data_dir = "./data"
max_open_files = 1000
cache_size = 1073741824
write_buffer_size = 67108864

[api]
listen_addr = "0.0.0.0:8080"
cors_origins = ["*"]
max_request_size = 10485760
rate_limit = 1000

[metrics]
enabled = true
listen_addr = "0.0.0.0:9090"
collection_interval = 15

[bridge]
enabled = true
min_signatures = 15
bridge_timeout = 3600
max_transfer_amount = 1000000000
supported_chains = ["ethereum", "polygon", "arbitrum", "optimism", "solana", "sui"]

[governance]
min_proposal_voting_power = 100000
proposal_delay = 86400
voting_period = 604800
quorum_percentage = 40
execution_delay = 86400

[staking]
min_stake_amount = 10000
min_lock_period = 86400
max_lock_period = 31536000
reward_rate = 0.05
commission_rate = 0.10

[cache]
enabled = true
redis_url = "redis://localhost:6379"
default_ttl = 300  # 5 minutes in seconds
max_cache_size = 1073741824  # 1GB

[cache.ttl]
blocks = 60        # 1 minute
latest_block = 10  # 10 seconds
metrics = 60       # 1 minute
validators = 300   # 5 minutes
network_status = 30 # 30 seconds
proposals = 60     # 1 minute
```

## API Reference

### Health Check
```bash
curl http://localhost:8080/health
```

### Get Network Metrics
```bash
curl http://localhost:8080/metrics
```

### Get Latest Block
```bash
curl http://localhost:8080/blocks/latest
```

### Get Balance
```bash
curl http://localhost:8080/balance/{address}
```

### Transfer Tokens
```bash
curl -X POST http://localhost:8080/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "from": "address1",
    "to": "address2",
    "amount": 1000000
  }'
```

### Stake Tokens
```bash
curl -X POST http://localhost:8080/staking/stake \
  -H "Content-Type: application/json" \
  -d '{
    "staker": "address",
    "amount": 100000,
    "lock_period": 86400
  }'
```

### Create Governance Proposal
```bash
curl -X POST http://localhost:8080/governance/proposals \
  -H "Content-Type: application/json" \
  -d '{
    "proposer": "address",
    "title": "Proposal Title",
    "description": "Proposal Description",
    "proposal_type": "ParameterChange",
    "parameters": []
  }'
```

### Initiate Bridge Transfer
```bash
curl -X POST http://localhost:8080/bridge/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "source_chain": "beaver",
    "target_chain": "ethereum",
    "sender": "address1",
    "recipient": "address2",
    "amount": 1000000
  }'
```

## Development

### Running Tests
```bash
cargo test
```

### Running Benchmarks
```bash
cargo bench
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## Deployment

### Production Deployment

1. Build for production:
```bash
cargo build --release
```

2. Create production configuration:
```bash
cp config.toml config.production.toml
# Edit config.production.toml with production settings
```

3. Start the network:
```bash
./target/release/beaver-network --config config.production.toml
```

### Docker Deployment

1. Build Docker image:
```bash
docker build -t beaver-network .
```

2. Run container:
```bash
docker run -p 8080:8080 -p 26656:26656 -p 9090:9090 beaver-network
```

## Monitoring

### Metrics Endpoints

- **Prometheus Metrics**: `http://localhost:9090/metrics`
- **Network Status**: `http://localhost:8080/network/status`
- **Health Check**: `http://localhost:8080/health`

### Key Metrics

- Total transactions processed
- Active validator count
- Total staked tokens
- Average block time
- Network uptime
- Bridge transfer count
- Governance proposal count
- Cache hit rate
- Cache memory usage
- Cache eviction count

### Redis Monitoring

Monitor Redis performance using:
```bash
# Basic Redis info
redis-cli info

# Memory usage
redis-cli info memory

# Cache statistics
redis-cli info stats

# Monitor cache operations in real-time
redis-cli monitor
```

Redis metrics are also exposed through the Prometheus endpoint.

## Security

### Consensus Security

- BFT consensus requires 2/3 of validators to agree
- Validators must stake minimum 1,000,000 BEAVER tokens
- Instant finality prevents chain reorganizations

### Bridge Security

- Multi-signature validation for cross-chain transfers
- Timeout mechanisms for failed transfers
- Validator reputation scoring

### Governance Security

- Minimum voting power requirements for proposals
- Quorum requirements for proposal execution
- Time-locked execution for critical changes

### Cache Security

- Redis authentication required in production
- Network isolation for Redis instances
- Regular cache invalidation for sensitive data
- Memory limits and eviction policies
- SSL/TLS encryption for Redis communication
- Rate limiting implemented through Redis

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Run the test suite
6. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

- **Documentation**: [docs.beaver-token.com](https://docs.beaver-token.com)
- **Discord**: [discord.gg/beaver-token](https://discord.gg/beaver-token)
- **GitHub Issues**: [github.com/beaver-token/beaver-network/issues](https://github.com/beaver-token/beaver-network/issues)

## Roadmap

- [ ] Mainnet launch
- [ ] Additional bridge integrations
- [ ] Mobile wallet support
- [ ] Advanced governance features
- [ ] Layer 2 scaling solutions
- [ ] Cross-chain DeFi integrations 