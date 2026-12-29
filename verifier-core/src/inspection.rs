// verifier-core/src/inspection.rs
//
// Structured context read from the SDK's decoded manifest report.
//
// - Only explicit SDK codes establish a check outcome; the headline status never
//   fills in missing evidence.
// - History follows explicit ingredient references only; dictionary order is not
//   an edit history, and absent fields are never invented.
// - Reported values are copied verbatim; nothing here interprets content truth.

use std::collections::{HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::identity::{self, IdentityClaim};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckOutcome
{
    Passed,
    Failed,
    Mixed,
    NotReported,
}

/// Validator-policy recognition; not creator reputation or content accuracy.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PolicyOutcome
{
    Recognized,
    NotAccepted,
    Mixed,
    NotReported,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceCategory
{
    Success,
    Informational,
    Failure,
    Unspecified,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceScope
{
    Active,
    Ingredient,
    Unscoped,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HistoryRelationship
{
    Current,
    Previous,
    Source,
}

/// One SDK validation entry, as supplied.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ValidationEvidence
{
    pub code: String,
    pub location: Option<String>,
    pub explanation: Option<String>,
    pub category: EvidenceCategory,
    pub scope: EvidenceScope,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckSummary
{
    pub binding: CheckOutcome,
    pub signature: CheckOutcome,
    pub timestamp: CheckOutcome,
    pub credential: PolicyOutcome,
    pub timestamp_authority: PolicyOutcome,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Validation
{
    #[serde(flatten)]
    pub checks: CheckSummary,

    pub evidence: Vec<ValidationEvidence>,
}

/// The active record's `signature_info`, using the SDK's field names.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SignerInfo
{
    pub common_name: Option<String>,
    pub issuer: Option<String>,
    pub cert_serial_number: Option<String>,
    pub time: Option<String>,
    pub alg: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HistoryAction
{
    pub code: String,
    pub when: Option<String>,
    pub tool: Option<String>,
    pub actors: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HistoryRecord
{
    pub id: String,
    pub relationship: HistoryRelationship,
    pub available: bool,
    pub title: Option<String>,
    pub signer: Option<String>,
    pub issuer: Option<String>,
    pub signing_time: Option<String>,
    pub recording_tool: Option<String>,
    pub actions: Vec<HistoryAction>,

    /// Checks scoped to this record only; never copied from the file's status.
    pub validation: CheckSummary,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct Inspection
{
    pub signer: Option<SignerInfo>,
    pub assertions: Option<Vec<Value>>,

    /// Decoded, never validated; see `identity`.
    pub identities: Vec<IdentityClaim>,
    pub validation: Option<Validation>,
    pub history: Vec<HistoryRecord>,
}

// -----------------------------------------------------------------------------
// Entry points
// -----------------------------------------------------------------------------

pub fn inspect_manifest_json(manifest_json: &str) -> Inspection
{
    serde_json::from_str::<Value>(manifest_json)
        .map(|report| inspect_manifest_report(&report))
        .unwrap_or_default()
}

pub fn inspect_manifest_report(report: &Value) -> Inspection
{
    let Some(report) = report.as_object() else
    {
        return Inspection::default();
    };

    let evidence = validation_evidence(report);
    let current = text(report.get("active_manifest"));
    let active = current.and_then(|id| manifest(report, id));
    let assertions = active.and_then(|m| m.get("assertions")).and_then(Value::as_array);

    Inspection
    {
        signer: active.and_then(|m| m.get("signature_info")).and_then(Value::as_object).map(signer_info),
        identities: assertions.map(|list| identity::identity_claims(list)).unwrap_or_default(),
        assertions: assertions.cloned(),
        validation: Some(Validation { checks: check_summary(&evidence, current, None), evidence: evidence.clone() }),
        history: provenance_records(report, &evidence),
    }
}

// -----------------------------------------------------------------------------
// Validation evidence
// -----------------------------------------------------------------------------

const CATEGORIES: [(&str, EvidenceCategory); 3] = [
    ("success", EvidenceCategory::Success),
    ("informational", EvidenceCategory::Informational),
    ("failure", EvidenceCategory::Failure),
];

const BINDING_SUCCESS: &[&str] = &[
    "assertion.dataHash.match", "assertion.bmffHash.match", "assertion.boxesHash.match",
    "assertion.collectionHash.match", "assertion.multiAssetHash.match",
];
const BINDING_FAILURE: &[&str] = &[
    "assertion.dataHash.mismatch", "assertion.dataHash.malformed", "assertion.bmffHash.mismatch",
    "assertion.bmffHash.malformed", "assertion.boxesHash.mismatch", "assertion.collectionHash.mismatch",
    "assertion.multiAssetHash.mismatch", "claim.hardBindings.missing",
];
const SIGNATURE_SUCCESS: &[&str] = &["claimSignature.validated"];
const SIGNATURE_FAILURE: &[&str] = &["claimSignature.mismatch", "claimSignature.missing"];
const TIMESTAMP_SUCCESS: &[&str] = &["timeStamp.validated"];
const TIMESTAMP_FAILURE: &[&str] = &[
    "timeStamp.malformed", "timeStamp.mismatch", "timeStamp.outsideValidity", "manifest.timestamp.invalid",
];
const CREDENTIAL_SUCCESS: &[&str] = &["signingCredential.trusted"];
const CREDENTIAL_FAILURE: &[&str] = &["signingCredential.untrusted"];
const CREDENTIAL_EXPIRED: &str = "signingCredential.expired";
const AUTHORITY_SUCCESS: &[&str] = &["timeStamp.trusted"];
const AUTHORITY_FAILURE: &[&str] = &["timeStamp.untrusted"];

/// Preserve grouped SDK outcomes, including notes accompanying successful validation.
fn validation_evidence(report: &Map<String, Value>) -> Vec<ValidationEvidence>
{
    let mut evidence = Vec::new();
    let results = report.get("validation_results").and_then(Value::as_object);

    push_group(&mut evidence, results.and_then(|r| r.get("activeManifest")), EvidenceScope::Active);

    for delta in results.and_then(|r| r.get("ingredientDeltas")).and_then(Value::as_array).into_iter().flatten()
    {
        push_group(&mut evidence, delta.get("validationDeltas"), EvidenceScope::Ingredient);
    }

    if evidence.is_empty()
    {
        push_entries(&mut evidence, report.get("validation_status"), EvidenceCategory::Unspecified, EvidenceScope::Unscoped);
    }

    let mut seen = HashSet::new();
    evidence.retain(|e| seen.insert((e.scope, e.category, e.code.clone(), e.location.clone())));
    evidence
}

fn push_group(evidence: &mut Vec<ValidationEvidence>, group: Option<&Value>, scope: EvidenceScope)
{
    let Some(group) = group.and_then(Value::as_object) else { return };

    for (key, category) in CATEGORIES
    {
        push_entries(evidence, group.get(key), category, scope);
    }
}

fn push_entries(evidence: &mut Vec<ValidationEvidence>, values: Option<&Value>, category: EvidenceCategory, scope: EvidenceScope)
{
    for entry in values.and_then(Value::as_array).into_iter().flatten()
    {
        let Some(code) = text(entry.get("code")) else { continue };

        evidence.push(ValidationEvidence
        {
            code: code.to_string(),
            location: text(entry.get("url")).map(str::to_string),
            explanation: text(entry.get("explanation")).map(str::to_string),
            category,
            scope,
        });
    }
}

/// A source record's results must not be attributed to the active file.
fn belongs_to(entry: &ValidationEvidence, current: Option<&str>, id: Option<&str>) -> bool
{
    match (entry.location.as_deref(), id.or(current))
    {
        (Some(location), Some(target)) =>
        {
            let path = format!("/c2pa/{}", target);
            let location = location.strip_prefix("self#jumbf=").unwrap_or("");
            location == path || location.starts_with(&format!("{}/", path))
        }
        _ => (id.is_none() || id == current) && entry.scope == EvidenceScope::Active,
    }
}

/// True when the SDK rejected a record only because a signing certificate is outside its
/// validity dates today. Without a timestamp from a time service it recognizes, the SDK
/// compares them to the system clock, so the same untouched file would change result once
/// its certificate expires. Unrecognized signers are fine here, as they are for the SDK.
pub fn rejected_only_by_current_date(report: &Value) -> bool
{
    let Some(report) = report.as_object() else { return false };

    let evidence = validation_evidence(report);
    let current = text(report.get("active_manifest"));
    let active = check_summary(&evidence, current, None);

    if active.binding != CheckOutcome::Passed || active.signature != CheckOutcome::Passed
    {
        return false;
    }

    let (expired, other): (Vec<_>, Vec<_>) = evidence.iter()
        .filter(|e| e.category == EvidenceCategory::Failure)
        .partition(|e| e.code == CREDENTIAL_EXPIRED);

    let signer_recognition_only = other.iter()
        .all(|e| CREDENTIAL_FAILURE.contains(&e.code.as_str()));
    let judged_by_current_date = expired.iter().all(|e|
    {
        let record = e.location.as_deref().and_then(record_id).or(current);
        let checks = check_summary(&evidence, current, record);
        checks.timestamp != CheckOutcome::Passed || checks.timestamp_authority == PolicyOutcome::NotAccepted
    });

    !expired.is_empty() && signer_recognition_only && judged_by_current_date
}

/// The record a location such as `self#jumbf=/c2pa/<id>/c2pa.signature` points into.
fn record_id(location: &str) -> Option<&str>
{
    location.strip_prefix("self#jumbf=/c2pa/")?.split('/').next()
}

fn outcome(entries: &[&ValidationEvidence], success: &[&str], failure: &[&str]) -> CheckOutcome
{
    let has_success = entries.iter().any(|e|
        success.contains(&e.code.as_str())
            && matches!(e.category, EvidenceCategory::Success | EvidenceCategory::Unspecified));
    let has_failure = entries.iter().any(|e|
        failure.contains(&e.code.as_str()) && e.category != EvidenceCategory::Success);

    match (has_success, has_failure)
    {
        (true, true) => CheckOutcome::Mixed,
        (_, true) => CheckOutcome::Failed,
        (true, _) => CheckOutcome::Passed,
        _ => CheckOutcome::NotReported,
    }
}

fn policy(outcome: CheckOutcome) -> PolicyOutcome
{
    match outcome
    {
        CheckOutcome::Passed => PolicyOutcome::Recognized,
        CheckOutcome::Failed => PolicyOutcome::NotAccepted,
        CheckOutcome::Mixed => PolicyOutcome::Mixed,
        CheckOutcome::NotReported => PolicyOutcome::NotReported,
    }
}

fn check_summary(evidence: &[ValidationEvidence], current: Option<&str>, id: Option<&str>) -> CheckSummary
{
    let scoped: Vec<&ValidationEvidence> = evidence.iter().filter(|e| belongs_to(e, current, id)).collect();

    CheckSummary
    {
        binding: outcome(&scoped, BINDING_SUCCESS, BINDING_FAILURE),
        signature: outcome(&scoped, SIGNATURE_SUCCESS, SIGNATURE_FAILURE),
        timestamp: outcome(&scoped, TIMESTAMP_SUCCESS, TIMESTAMP_FAILURE),
        credential: policy(outcome(&scoped, CREDENTIAL_SUCCESS, CREDENTIAL_FAILURE)),
        timestamp_authority: policy(outcome(&scoped, AUTHORITY_SUCCESS, AUTHORITY_FAILURE)),
    }
}

// -----------------------------------------------------------------------------
// Provenance history
// -----------------------------------------------------------------------------

/// Follow explicit ingredient references only. Dictionary order is not an edit history.
fn provenance_records(report: &Map<String, Value>, evidence: &[ValidationEvidence]) -> Vec<HistoryRecord>
{
    let Some(current) = text(report.get("active_manifest")) else { return Vec::new() };
    if report.get("manifests").and_then(Value::as_object).is_none()
    {
        return Vec::new();
    }

    let mut pending = VecDeque::from([(current.to_string(), HistoryRelationship::Current)]);
    let mut visited = HashSet::new();
    let mut history = Vec::new();

    while let Some((id, relationship)) = pending.pop_front()
    {
        if !visited.insert(id.clone())
        {
            continue;
        }

        let entry = manifest(report, &id);
        let signature = entry.and_then(|m| m.get("signature_info"));

        for ingredient in entry.and_then(|m| m.get("ingredients")).and_then(Value::as_array).into_iter().flatten()
        {
            if let Some(next) = text(ingredient.get("active_manifest"))
            {
                let relationship = if text(ingredient.get("relationship")) == Some("parentOf")
                {
                    HistoryRelationship::Previous
                }
                else
                {
                    HistoryRelationship::Source
                };
                pending.push_back((next.to_string(), relationship));
            }
        }

        history.push(HistoryRecord
        {
            validation: check_summary(evidence, Some(current), Some(&id)),
            relationship,
            available: entry.is_some(),
            title: owned(entry.and_then(|m| m.get("title"))),
            signer: owned(signature.and_then(|s| s.get("common_name"))),
            issuer: owned(signature.and_then(|s| s.get("issuer"))),
            signing_time: owned(signature.and_then(|s| s.get("time"))),
            recording_tool: entry.and_then(recording_tool),
            actions: entry.map(recorded_actions).unwrap_or_default(),
            id,
        });
    }

    history
}

fn recording_tool(manifest: &Map<String, Value>) -> Option<String>
{
    owned(manifest.get("claim_generator")).or_else(||
    {
        let names: Vec<&str> = manifest.get("claim_generator_info").and_then(Value::as_array)?
            .iter().filter_map(agent_name).collect();
        (!names.is_empty()).then(|| names.join(", "))
    })
}

fn recorded_actions(manifest: &Map<String, Value>) -> Vec<HistoryAction>
{
    let mut actions = Vec::new();

    for assertion in manifest.get("assertions").and_then(Value::as_array).into_iter().flatten()
    {
        if !text(assertion.get("label")).is_some_and(|label| label.starts_with("c2pa.actions"))
        {
            continue;
        }

        let Some(data) = assertion.get("data").and_then(Value::as_object) else { continue };
        let agents = data.get("softwareAgents").and_then(Value::as_array);

        for action in data.get("actions").and_then(Value::as_array).into_iter().flatten()
        {
            let Some(code) = text(action.get("action")) else { continue };

            let agent = match action.get("softwareAgentIndex")
            {
                Some(index) if index.is_number() =>
                    index.as_u64().and_then(|i| agents?.get(usize::try_from(i).ok()?)),
                _ => action.get("softwareAgent"),
            };

            actions.push(HistoryAction
            {
                code: code.to_string(),
                when: owned(action.get("when")),
                tool: agent.and_then(agent_name).map(str::to_string),
                actors: action.get("actors").and_then(Value::as_array)
                    .map(|actors| actors.iter().filter_map(agent_name).map(str::to_string).collect())
                    .unwrap_or_default(),
            });
        }
    }

    actions
}

fn signer_info(signature: &Map<String, Value>) -> SignerInfo
{
    SignerInfo
    {
        common_name: owned(signature.get("common_name")),
        issuer: owned(signature.get("issuer")),
        cert_serial_number: owned(signature.get("cert_serial_number")),
        time: owned(signature.get("time")),
        alg: owned(signature.get("alg")),
    }
}

// -----------------------------------------------------------------------------
// Defensive readers: absent or non-string values never become invented content.
// -----------------------------------------------------------------------------

fn manifest<'a>(report: &'a Map<String, Value>, id: &str) -> Option<&'a Map<String, Value>>
{
    report.get("manifests")?.as_object()?.get(id)?.as_object()
}

fn text(value: Option<&Value>) -> Option<&str>
{
    value?.as_str().filter(|s| !s.is_empty())
}

fn owned(value: Option<&Value>) -> Option<String>
{
    text(value).map(str::to_string)
}

fn agent_name(value: &Value) -> Option<&str>
{
    text(Some(value)).or_else(|| text(value.get("name")))
}

#[cfg(test)]
mod tests
{
    use super::*;
    use serde_json::json;

    fn finding(code: &str, id: &str) -> Value
    {
        json!({ "code": code, "url": format!("self#jumbf=/c2pa/{}/c2pa.signature", id) })
    }

    #[test]
    fn keeps_integrity_separate_from_credential_acceptance()
    {
        let inspection = inspect_manifest_report(&json!({ "active_manifest": "current", "validation_results": { "activeManifest": {
            "success": [finding("assertion.dataHash.match", "current"), finding("claimSignature.validated", "current"),
                finding("timeStamp.validated", "current"), finding("timeStamp.trusted", "current")],
            "failure": [finding("signingCredential.untrusted", "current")]
        } } }));
        let checks = inspection.validation.unwrap().checks;

        assert_eq!(checks.binding, CheckOutcome::Passed);
        assert_eq!(checks.signature, CheckOutcome::Passed);
        assert_eq!(checks.credential, PolicyOutcome::NotAccepted);
        assert_eq!(checks.timestamp_authority, PolicyOutcome::Recognized);
    }

    fn expired_report(success: &[&str], failure: &[&str]) -> Value
    {
        let findings = |codes: &[&str]| codes.iter().map(|code| finding(code, "current")).collect::<Vec<_>>();
        json!({ "active_manifest": "current", "validation_results": { "activeManifest": {
            "success": findings(success), "failure": findings(failure)
        } } })
    }

    #[test]
    fn certificate_expiry_alone_is_a_current_date_rejection()
    {
        let passed = ["assertion.dataHash.match", "claimSignature.validated"];

        assert!(rejected_only_by_current_date(&expired_report(&passed, &["signingCredential.expired"])));
        assert!(rejected_only_by_current_date(
            &expired_report(&passed, &["signingCredential.expired", "signingCredential.untrusted"])));
    }

    #[test]
    fn other_failures_are_never_excused_by_expiry()
    {
        let passed = ["assertion.dataHash.match", "claimSignature.validated"];

        for failure in ["assertion.dataHash.mismatch", "claimSignature.mismatch", "assertion.hashedURI.mismatch", "signingCredential.invalid"]
        {
            assert!(!rejected_only_by_current_date(&expired_report(&passed, &["signingCredential.expired", failure])));
        }

        assert!(!rejected_only_by_current_date(&expired_report(&passed, &["signingCredential.untrusted"])));
        assert!(!rejected_only_by_current_date(&expired_report(&passed[..1], &["signingCredential.expired"])));
        assert!(!rejected_only_by_current_date(&expired_report(&passed[1..], &["signingCredential.expired"])));
    }

    #[test]
    fn expiry_at_a_verified_signing_time_still_fails()
    {
        let passed = ["assertion.dataHash.match", "claimSignature.validated", "timeStamp.validated"];
        assert!(!rejected_only_by_current_date(&expired_report(&passed, &["signingCredential.expired"])));

        let recognized = [&passed[..], &["timeStamp.trusted"]].concat();
        assert!(!rejected_only_by_current_date(&expired_report(&recognized, &["signingCredential.expired"])));
    }

    /// The shape of a real Pixel photo or ChatGPT image whose certificate has since expired.
    #[test]
    fn a_timestamp_from_an_unrecognized_service_is_not_a_verified_signing_time()
    {
        let mut report = expired_report(
            &["assertion.dataHash.match", "claimSignature.validated", "timeStamp.validated"],
            &["signingCredential.expired", "signingCredential.untrusted"]);
        report["validation_results"]["activeManifest"]["informational"] = json!([finding("timeStamp.untrusted", "current")]);
        assert!(rejected_only_by_current_date(&report));

        for failure in ["assertion.dataHash.mismatch", "claimSignature.mismatch", "assertion.hashedURI.mismatch", "signingCredential.invalid"]
        {
            let mut changed = report.clone();
            changed["validation_results"]["activeManifest"]["failure"].as_array_mut().unwrap().push(finding(failure, "current"));
            assert!(!rejected_only_by_current_date(&changed), "{failure}");
        }

        let source = |failures: &[&str]| json!([{ "validationDeltas": {
            "success": [finding("timeStamp.validated", "source")],
            "informational": [finding("timeStamp.untrusted", "source")],
            "failure": failures.iter().map(|code| finding(code, "source")).collect::<Vec<_>>()
        } }]);

        report["validation_results"]["ingredientDeltas"] = source(&["signingCredential.expired", "signingCredential.untrusted"]);
        assert!(rejected_only_by_current_date(&report));

        report["validation_results"]["ingredientDeltas"] = source(&["signingCredential.expired", "claimSignature.mismatch"]);
        assert!(!rejected_only_by_current_date(&report));
    }

    #[test]
    fn does_not_infer_unreported_checks_or_invent_history()
    {
        let inspection = inspect_manifest_report(&json!({ "active_manifest": "one", "manifests": { "one": { "signature_info": { "time": "2026-10-08" } } } }));
        let checks = inspection.validation.unwrap().checks;

        assert_eq!(checks.binding, CheckOutcome::NotReported);
        assert_eq!(checks.timestamp, CheckOutcome::NotReported);
        assert_eq!(checks.credential, PolicyOutcome::NotReported);
        assert_eq!(inspection.history[0].signer, None);
        assert!(inspection.history[0].actions.is_empty());

        for broken in ["null", "{broken", "[]"]
        {
            assert_eq!(inspect_manifest_json(broken), Inspection::default());
        }
    }

    #[test]
    fn scopes_source_evidence_to_its_own_record()
    {
        let inspection = inspect_manifest_report(&json!({
            "active_manifest": "current",
            "manifests": { "current": { "ingredients": [{ "active_manifest": "source", "relationship": "componentOf" }] }, "source": {} },
            "validation_results": {
                "activeManifest": { "success": [finding("claimSignature.validated", "current")], "failure": [finding("assertion.dataHash.mismatch", "current")] },
                "ingredientDeltas": [{ "validationDeltas": { "success": [finding("assertion.dataHash.match", "source")], "failure": [finding("claimSignature.mismatch", "source")] } }]
            }
        }));

        assert_eq!(inspection.validation.unwrap().checks.binding, CheckOutcome::Failed);
        assert_eq!(inspection.history[1].relationship, HistoryRelationship::Source);
        assert_eq!(inspection.history[1].validation.binding, CheckOutcome::Passed);
        assert_eq!(inspection.history[1].validation.signature, CheckOutcome::Failed);
    }

    #[test]
    fn follows_explicit_references_and_stops_cycles()
    {
        let inspection = inspect_manifest_report(&json!({ "active_manifest": "current", "manifests": {
            "current": { "title": "Final", "signature_info": { "common_name": "Signing service", "issuer": "Issuer", "alg": "Es256" },
                "assertions": [{ "label": "c2pa.actions.v2", "data": { "softwareAgents": [{ "name": "Crop tool" }],
                    "actions": [{ "action": "c2pa.cropped", "softwareAgentIndex": 0 }, { "action": "c2pa.edited", "softwareAgentIndex": 9 }] } }],
                "ingredients": [{ "active_manifest": "parent", "relationship": "parentOf" }, { "active_manifest": "unavailable" }] },
            "parent": { "ingredients": [{ "active_manifest": "current", "relationship": "parentOf" }] },
            "unrelated": {}
        } }));
        let ids: Vec<&str> = inspection.history.iter().map(|r| r.id.as_str()).collect();

        assert_eq!(ids, ["current", "parent", "unavailable"]);
        assert_eq!(inspection.history[1].relationship, HistoryRelationship::Previous);
        assert!(!inspection.history[2].available);
        assert_eq!(inspection.history[0].actions[0].tool.as_deref(), Some("Crop tool"));
        assert_eq!(inspection.history[0].actions[1].tool, None);
        assert_eq!(inspection.signer.unwrap().alg.as_deref(), Some("Es256"));
        assert_eq!(inspection.assertions.unwrap().len(), 1);
    }

    #[test]
    fn reads_older_findings_and_deduplicates()
    {
        let entry = json!({ "code": "assertion.dataHash.mismatch", "url": "self#jumbf=/claim/hash" });
        let validation = inspect_manifest_report(&json!({ "validation_status": [entry.clone(), entry, { "code": 4 }, null] })).validation.unwrap();

        assert_eq!(validation.evidence.len(), 1);
        assert_eq!(validation.evidence[0].category, EvidenceCategory::Unspecified);
        assert_eq!(validation.evidence[0].scope, EvidenceScope::Unscoped);
    }
}
