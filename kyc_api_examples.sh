#!/usr/bin/env bash
set -euo pipefail

BASE_URL="http://localhost:8080"

echo "Health check (plain text):"
curl -sS "$BASE_URL/healthz"
echo
echo

echo "=== Create a LegalEntity ==="
PARTY=$(curl -sS -X POST "$BASE_URL/parties" \
  -H 'content-type: application/json' \
  -d '{
    "kind":"LegalEntity",
    "legal_name":"Alpha Global Fund SICAV",
    "legal_form":"SICAV",
    "incorporation":{"country":"LU"},
    "identifiers":[{"r#type":"LEI","value":"5493001KJTIIGC8Y1R12"}],
    "addresses":[{"r#type":"registered","line1":"1, Rue Example","city":"Luxembourg","country":"LU"}],
    "licenses":[], "tax_residencies":[],
    "status":"Active",
    "created_at":"2025-09-19T00:00:00Z",
    "updated_at":"2025-09-19T00:00:00Z"
  }')
echo "$PARTY" | jq .
PARTY_ID=$(echo "$PARTY" | jq -r '.LegalEntity.party_id')
echo "Stored LegalEntity Party ID: $PARTY_ID"
echo

echo "Fetch that LegalEntity:"
curl -sS "$BASE_URL/parties/$PARTY_ID" | jq .
echo

echo "=== Create a NaturalPerson ==="
PERSON=$(curl -sS -X POST "$BASE_URL/parties" \
  -H 'content-type: application/json' \
  -d '{
    "kind":"NaturalPerson",
    "full_name":"Jane Doe",
    "dob":"1980-01-01",
    "nationalities":["GB"],
    "pep_status":"None",
    "id_docs":[{"kind":"Passport","number":"123456789","country":"GB","issued_on":"2015-01-01","expires_on":"2025-01-01"}],
    "addresses":[{"r#type":"residential","line1":"42 Example St","city":"London","country":"GB"}],
    "created_at":"2025-09-19T00:00:00Z",
    "updated_at":"2025-09-19T00:00:00Z"
  }')
echo "$PERSON" | jq .
PERSON_ID=$(echo "$PERSON" | jq -r '.NaturalPerson.party_id')
echo "Stored NaturalPerson Party ID: $PERSON_ID"
echo

echo "Fetch that NaturalPerson:"
curl -sS "$BASE_URL/parties/$PERSON_ID" | jq .
echo

echo "=== Create a KycCase for the LegalEntity ==="
CASE=$(curl -sS -X POST "$BASE_URL/kyc-cases" \
  -H 'content-type: application/json' \
  -d "{
    \"kyc_case_id\": \"00000000-0000-0000-0000-000000000000\",
    \"for_party_id\": \"$PARTY_ID\",
    \"for_engagement_id\": \"00000000-0000-0000-0000-000000000111\",
    \"opened_at\": \"2025-09-19T12:00:00Z\",
    \"status\": \"Open\",
    \"screening_results\": [],
    \"evidence\": [],
    \"risk_assessment\": null,
    \"decision\": null
  }")
echo "$CASE" | jq .
CASE_ID=$(echo "$CASE" | jq -r '.kyc_case_id')
echo "Stored KycCase ID: $CASE_ID"
echo

echo "Fetch that KycCase:"
curl -sS "$BASE_URL/kyc-cases/$CASE_ID" | jq .
echo
