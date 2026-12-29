// verifier-core/src/copy.rs
//
// Shared English wording for statuses, reasons, and provenance context.
// `copy/en.json` is the single source; the UI's i18n dictionary spreads the same file.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::{CheckOutcome, HistoryRelationship, PolicyOutcome, VerificationReason, VerificationStatus};

#[derive(Deserialize, Debug)]
pub struct StatusCopy
{
    pub badge: String,
    pub line: String,
    pub summary: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct ByStatus<T>
{
    pub verified_intact: T,
    pub tampered: T,
    pub unsigned: T,
    pub unverifiable: T,
    pub unsupported: T,
}

impl<T> ByStatus<T>
{
    pub fn get(&self, status: &VerificationStatus) -> &T
    {
        match status
        {
            VerificationStatus::VerifiedIntact => &self.verified_intact,
            VerificationStatus::Tampered => &self.tampered,
            VerificationStatus::Unsigned => &self.unsigned,
            VerificationStatus::Unverifiable => &self.unverifiable,
            VerificationStatus::Unsupported => &self.unsupported,
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct ReasonCopy
{
    pub unsupported_mime: String,
    pub c2pa_parse_error: String,
    pub c2pa_remote_manifest: String,
    pub c2pa_no_manifest: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InspectionCopy
{
    pub active_record: String,
    pub hash_check: String,
    pub ingredient_record: String,
    pub sdk_report: String,
    pub no_findings: String,
    pub trust_note: String,
    pub trust_explanation: String,
    pub details: String,
    pub binding: String,
    pub signature: String,
    pub credential: String,
    pub timestamp: String,
    pub passed: String,
    pub failed: String,
    pub mixed: String,
    #[serde(rename = "not_reported")]
    pub not_reported: String,
    pub binding_match: String,
    pub timestamp_recognized: String,
    pub timestamp_not_accepted: String,
    pub timestamp_mixed: String,
    pub timestamp_not_reported: String,
    pub recognized: String,
    #[serde(rename = "not_accepted")]
    pub not_accepted: String,
    pub sdk_basis: String,
    pub messages: HashMap<String, String>,
}

/// Used only when the person running the check supplies a trust list.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrustListCopy
{
    pub heading: String,
    pub listed: String,
    pub not_listed: String,
    pub not_compared: String,
    pub not_listed_note: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CertificatesCopy
{
    pub heading: String,
    pub note: String,
    pub subject: String,
    pub organization: String,
    pub issuer: String,
    pub serial_number: String,
    pub valid_from: String,
    pub valid_until: String,
    pub signing_certificate: String,
    pub issuing_certificate: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IdentityCopy
{
    pub heading: String,
    pub reported: String,
    pub note: String,
    pub linked_accounts: String,
    pub certificate_identity: String,
    pub other_claim: String,
    pub service: String,
    pub issued: String,
    pub account: String,
    pub verified_at: String,
    pub signed_by: String,
    pub unreadable: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCopy
{
    pub heading: String,
    pub reported: String,
    pub this_file: String,
    pub source_record: String,
    pub earlier_record: String,
    pub untitled: String,
    pub recorded_actions: String,
    pub note: String,
    pub invalid_note: String,
    pub empty: String,
    pub missing: String,
    pub actor: String,
    pub tool: String,
    pub signer: String,
    pub issuer: String,
    pub signing_time: String,
    pub action_time: String,
    pub unknown_signer: String,
    pub no_actions: String,
    pub actions: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Catalog
{
    pub status: ByStatus<StatusCopy>,
    pub result_context: ByStatus<String>,
    pub reasons: ReasonCopy,
    pub inspection: InspectionCopy,
    pub trust_list: TrustListCopy,
    pub certificates: CertificatesCopy,
    pub identity: IdentityCopy,
    pub history: HistoryCopy,
}

pub fn en() -> &'static Catalog
{
    static EN: OnceLock<Catalog> = OnceLock::new();
    EN.get_or_init(|| serde_json::from_str(include_str!("../copy/en.json")).expect("copy/en.json must match copy::Catalog"))
}

impl Catalog
{
    pub fn reason(&self, reason: &VerificationReason) -> &str
    {
        match reason
        {
            VerificationReason::UnsupportedMime => &self.reasons.unsupported_mime,
            VerificationReason::C2paParseError => &self.reasons.c2pa_parse_error,
            VerificationReason::C2paRemoteManifest => &self.reasons.c2pa_remote_manifest,
            VerificationReason::C2paNoManifest => &self.reasons.c2pa_no_manifest,
        }
    }

    pub fn check(&self, outcome: CheckOutcome) -> &str
    {
        let c = &self.inspection;
        match outcome
        {
            CheckOutcome::Passed => &c.passed,
            CheckOutcome::Failed => &c.failed,
            CheckOutcome::Mixed => &c.mixed,
            CheckOutcome::NotReported => &c.not_reported,
        }
    }

    pub fn binding(&self, outcome: CheckOutcome) -> &str
    {
        match outcome
        {
            CheckOutcome::Passed => &self.inspection.binding_match,
            other => self.check(other),
        }
    }

    pub fn policy(&self, outcome: PolicyOutcome) -> &str
    {
        let c = &self.inspection;
        match outcome
        {
            PolicyOutcome::Recognized => &c.recognized,
            PolicyOutcome::NotAccepted => &c.not_accepted,
            PolicyOutcome::Mixed => &c.mixed,
            PolicyOutcome::NotReported => &c.not_reported,
        }
    }

    /// Timestamp validity and authority recognition remain separate facts.
    pub fn timestamp(&self, timestamp: CheckOutcome, authority: PolicyOutcome) -> &str
    {
        let c = &self.inspection;
        match (timestamp, authority)
        {
            (CheckOutcome::Passed, PolicyOutcome::Recognized) => &c.timestamp_recognized,
            (CheckOutcome::Passed, PolicyOutcome::NotAccepted) => &c.timestamp_not_accepted,
            (CheckOutcome::Passed, PolicyOutcome::Mixed) => &c.timestamp_mixed,
            (CheckOutcome::Passed, PolicyOutcome::NotReported) => &c.timestamp_not_reported,
            (other, _) => self.check(other),
        }
    }

    pub fn relationship(&self, relationship: HistoryRelationship, available: bool) -> &str
    {
        let h = &self.history;
        match (available, relationship)
        {
            (false, _) => &h.missing,
            (_, HistoryRelationship::Current) => &h.this_file,
            (_, HistoryRelationship::Source) => &h.source_record,
            (_, HistoryRelationship::Previous) => &h.earlier_record,
        }
    }

    /// Known codes get a short explanation; unknown codes stay as supplied.
    pub fn action<'a>(&'a self, code: &'a str) -> &'a str
    {
        self.history.actions.get(code).map(String::as_str).unwrap_or(code)
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn shared_copy_parses()
    {
        assert_eq!(super::en().status.verified_intact.badge, "Integrity validated");
    }
}
