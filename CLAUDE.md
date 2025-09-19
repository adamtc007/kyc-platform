# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a KYC (Know Your Customer) platform built in Rust using a workspace structure with two main packages:

- **kyc-domain**: Core domain types and data structures for all KYC entities
- **kyc-service**: Axum-based web service providing REST APIs for KYC operations

## Development Commands

### Building and Running
```bash
# Build the entire workspace
cargo build

# Run the KYC service (starts on http://localhost:8080)
cargo run -p kyc-service

# Build specific packages
cargo build -p kyc-domain
cargo build -p kyc-service
```

### Testing
```bash
# Run all tests across workspace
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

# Type check without building
cargo check
```

### API Testing
```bash
# Test API endpoints with sample data
./kyc_api_examples.sh
```

## Architecture

### Domain Model (kyc-domain/src/lib.rs)
All domain types are fully serializable with comprehensive serde support:

- **Party**: Enum supporting `LegalEntity` and `NaturalPerson` with complete identity data structures
- **KycCase**: Investigation cases with status tracking, evidence collection, and decision workflow
- **Engagement**: Client relationships with transaction profiles and product information
- **Evidence**: Document evidence with verification tracking and file references
- **ScreeningResult**: Sanctions, PEP, and adverse media screening with match details
- **RiskAssessment**: Risk scoring with configurable factors, methodology, and approval workflow
- **OwnershipEdge**: Entity ownership relationships with percentage and control basis
- **RoleAssignment**: Role-based assignments within legal entities

### Service Layer (kyc-service/src/main.rs)
Minimal Axum REST service with:

- Health check endpoint (`GET /healthz`)
- Sample KYC data endpoint (`GET /`) - returns complete KYC case with legal entity
- Runs on `0.0.0.0:8080` for external access
- Uses tokio async runtime

### Key Dependencies
- **serde**: Serialization with tagged enum support (`#[serde(tag="kind")]`)
- **uuid**: v4 UUIDs for all entity identification
- **chrono**: UTC timestamps and date handling
- **axum**: Web framework (v0.7)
- **anyhow**: Error handling

## Development Notes

- All domain types implement `Serialize`, `Deserialize`, `Clone`, and `Debug`
- Consistent UUID-based entity identification across all types
- UTC timestamps with microsecond precision for audit trails
- Raw Rust keywords escaped with `r#` (e.g., `r#type` for JSON "type" fields)
- Current service provides sample data only - implement persistence layer as needed
- API test script demonstrates expected JSON structure for legal entities, natural persons, and KYC cases