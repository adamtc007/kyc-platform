# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a KYC (Know Your Customer) platform written in Rust using a workspace structure. The project consists of:

- **kyc-domain**: Core domain types and data structures for KYC entities (parties, cases, evidence, etc.)
- **kyc-service**: A web service built with Axum that provides REST APIs for KYC operations

## Development Commands

### Building and Running
```bash
# Build the entire workspace
cargo build

# Run the KYC service
cargo run -p kyc-service

# Build specific package
cargo build -p kyc-domain
cargo build -p kyc-service
```

### Testing
```bash
# Run all tests
cargo test

# Run tests for specific package
cargo test -p kyc-domain
cargo test -p kyc-service
```

### Code Quality
```bash
# Check code formatting
cargo fmt --check

# Format code
cargo fmt

# Run clippy linting
cargo clippy

# Check without building
cargo check
```

## Architecture

### Domain Model (kyc-domain)
The domain layer defines core KYC entities with full serde serialization support:

- **Party**: Enum for `LegalEntity` or `NaturalPerson` with comprehensive identity data
- **KycCase**: Represents a KYC investigation case with status, evidence, and decisions
- **Engagement**: Client relationship and transaction profile information
- **Evidence**: Document evidence with verification tracking
- **ScreeningResult**: Sanctions, PEP, and adverse media screening outcomes
- **RiskAssessment**: Risk scoring with factors and approvals

### Service Layer (kyc-service)
Axum-based REST API service running on port 8080 with:

- Health check endpoint (`/healthz`)
- Sample KYC case generation endpoint (`/`)
- Uses tokio async runtime
- JSON responses with comprehensive KYC data structures

### Key Dependencies
- **serde**: Serialization/deserialization for all domain types
- **axum**: Web framework for REST APIs
- **uuid**: Unique identifiers for all entities
- **chrono**: Date/time handling with UTC timestamps
- **anyhow**: Error handling

## Testing the API

Use the provided `kyc_api_examples.sh` script to test API endpoints with sample data for legal entities, natural persons, and KYC cases.

## Development Notes

- All domain types implement `Serialize`, `Deserialize`, `Clone`, and `Debug`
- UUIDs are used consistently for entity identification
- Timestamps use `DateTime<Utc>` for consistency
- The service currently provides sample data; implement actual persistence as needed
- Use `#[serde(tag="kind")]` pattern for enum serialization