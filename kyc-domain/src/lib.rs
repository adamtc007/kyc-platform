use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{NaiveDate, DateTime, Utc};

#[derive(Serialize,Deserialize,Clone,Debug)]
#[serde(tag="kind")]
pub enum Party {
    LegalEntity(LegalEntity),
    NaturalPerson(NaturalPerson),
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct LegalEntity {
    pub party_id: Uuid,
    pub legal_name: String,
    pub legal_form: String,
    pub incorporation: Incorporation,
    pub identifiers: Vec<Identifier>,
    pub addresses: Vec<Address>,
    pub licenses: Vec<License>,
    pub tax_residencies: Vec<TaxResidency>,
    pub status: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct NaturalPerson {
    pub party_id: Uuid,
    pub full_name: String,
    pub dob: Option<NaiveDate>,
    pub nationalities: Vec<String>,
    pub pep_status: Option<PepStatus>,
    pub id_docs: Vec<IdDocument>,
    pub addresses: Vec<Address>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Incorporation {
    pub country: String,
    pub register: Option<String>,
    pub number: Option<String>,
    pub date: Option<NaiveDate>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Identifier {
    pub r#type: String,
    pub value: String,
    pub issuing_country: Option<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Address {
    pub r#type: String,
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct License {
    pub authority: String,
    pub number: String,
    pub status: String,
    pub valid_from: Option<NaiveDate>,
    pub valid_to: Option<NaiveDate>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct TaxResidency {
    pub country: String,
    pub tin: Option<String>,
    pub fatca_classification: Option<String>,
    pub crs_classification: Option<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub enum PepStatus { None, PEP, CloseAssociate }

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct IdDocument {
    pub kind: String,
    pub number: String,
    pub country: String,
    pub issued_on: Option<NaiveDate>,
    pub expires_on: Option<NaiveDate>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct OwnershipEdge {
    pub edge_id: Uuid,
    pub from_party_id: Uuid,
    pub to_party_id: Uuid,
    pub ownership_pct: Option<f64>,
    pub control_basis: String,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub source_evidence_id: Option<Uuid>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct RoleAssignment {
    pub role_id: Uuid,
    pub party_id: Uuid,
    pub legal_entity_id: Uuid,
    pub role: String,
    pub authority_scope: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Engagement {
    pub engagement_id: Uuid,
    pub client_party_id: Uuid,
    pub products: Vec<String>,
    pub purpose: Option<String>,
    pub expected_txn_profile: Option<TxnProfile>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct TxnProfile {
    pub settlement_volume_monthly: Option<u64>,
    pub fx_turnover_monthly_usd: Option<u64>,
    pub countries: Vec<String>,
    pub currencies: Vec<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct KycCase {
    pub kyc_case_id: Uuid,
    pub for_party_id: Uuid,
    pub for_engagement_id: Uuid,
    pub opened_at: DateTime<Utc>,
    pub status: String,
    pub screening_results: Vec<ScreeningResult>,
    pub evidence: Vec<Evidence>,
    pub risk_assessment: Option<RiskAssessment>,
    pub decision: Option<Decision>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Evidence {
    pub evidence_id: Uuid,
    pub doctype: String,
    pub issued_by: Option<String>,
    pub issued_on: Option<NaiveDate>,
    pub expires_on: Option<NaiveDate>,
    pub identifier: Option<String>,
    pub file_ref: Option<String>,
    pub hash_sha256: Option<String>,
    pub verified_by: Option<String>,
    pub verified_on: Option<DateTime<Utc>>,
    pub verification_result: Option<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct ScreeningResult {
    pub screening_id: Uuid,
    pub target_party_id: Uuid,
    pub provider: String,
    pub as_of: DateTime<Utc>,
    pub query_terms: Vec<String>,
    pub sanctions_matches: Vec<Match>,
    pub pep_matches: Vec<Match>,
    pub adverse_media: Vec<Match>,
    pub disposition: String,
    pub raw_snapshot_ref: Option<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Match {
    pub name: String,
    pub strength: String,
    pub lists: Vec<String>,
    pub details: Option<String>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct RiskAssessment {
    pub risk_id: Uuid,
    pub as_of: DateTime<Utc>,
    pub methodology_version: String,
    pub factors: Vec<RiskFactor>,
    pub score: u8,
    pub level: String,
    pub controls_applied: Vec<String>,
    pub rationale: String,
    pub approvals: Vec<Approval>,
}

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct RiskFactor { pub name: String, pub value: String, pub weight: f32 }

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Approval { pub by: String, pub at: DateTime<Utc> }

#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Decision {
    pub status: String,
    pub decided_by: String,
    pub decided_at: DateTime<Utc>,
    pub notes: Option<String>,
}
