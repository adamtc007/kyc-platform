# KYC Platform

A Know Your Customer (KYC) platform built in Rust, providing comprehensive data structures and REST APIs for customer due diligence, risk assessment, and compliance workflows.

## Features

- **Comprehensive Domain Model**: Rich data structures for parties (legal entities & natural persons), KYC cases, evidence, screening results, and risk assessments
- **REST API Service**: Axum-based web service with JSON APIs
- **Type Safety**: Full Rust type safety with serde serialization
- **UUID-based Identity**: Consistent entity identification across the platform
- **Compliance Ready**: Structured for regulatory compliance with evidence tracking and audit trails

## Quick Start

### Prerequisites
- Rust 1.70+
- Cargo

### Installation & Running
```bash
# Clone and navigate to the project
cd kyc-platform

# Build the workspace
cargo build

# Run the KYC service (starts on http://localhost:8080)
cargo run -p kyc-service

# In another terminal, test the API
./kyc_api_examples.sh
```

## Project Structure

```
kyc-platform/
├── kyc-domain/          # Core domain types and data structures
│   └── src/lib.rs       # KYC entities (Party, KycCase, Evidence, etc.)
├── kyc-service/         # REST API service
│   └── src/main.rs      # Axum web server with endpoints
├── example_data/        # Sample JSON data
│   └── sample_party.json
└── kyc_api_examples.sh  # API testing script
```

## API Endpoints

### Health Check
```bash
GET /healthz
# Returns: "ok"
```

### Sample KYC Data
```bash
GET /
# Returns: Complete KYC case with sample legal entity and party data
```

## Domain Entities

### Party Types
- **LegalEntity**: Companies, funds, trusts with incorporation details
- **NaturalPerson**: Individuals with identity documents and PEP status

### Core Entities
- **KycCase**: Investigation cases with status tracking
- **Evidence**: Document evidence with verification
- **ScreeningResult**: Sanctions, PEP, and adverse media screening
- **RiskAssessment**: Risk scoring with methodology and approvals
- **Engagement**: Client relationships and transaction profiles

## Development

### Building
```bash
# Build entire workspace
cargo build

# Build specific packages
cargo build -p kyc-domain
cargo build -p kyc-service
```

### Testing
```bash
# Run all tests
cargo test

# Test specific package
cargo test -p kyc-domain
```

### Code Quality
```bash
# Format code
cargo fmt

# Run linting
cargo clippy

# Check without building
cargo check
```

## Example Usage

The service provides sample KYC data when called. Here's an example response structure:

```json
{
  "kyc_case": {
    "kyc_case_id": "uuid",
    "for_party_id": "uuid",
    "status": "Open",
    "screening_results": [],
    "evidence": [],
    "risk_assessment": null,
    "decision": null
  },
  "party": {
    "kind": "LegalEntity",
    "legal_name": "Alpha Global Fund SICAV",
    "legal_form": "SICAV",
    "incorporation": {
      "country": "LU",
      "register": "RCS"
    }
  }
}
```

## License

This project is a development scaffold for KYC compliance systems.
