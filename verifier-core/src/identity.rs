// verifier-core/src/identity.rs
//
// CAWG identity assertions, decoded but NOT validated. The SDK skips identity
// validation in sync mode, and confirming linked-account claims (did:web) would
// require a network lookup, which this verifier never performs. Everything here
// is reported content: a named identity does not establish who made the image.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use coset::cbor::value::Value as Cbor;
use coset::{CborSerializable, CoseSign1, Label, TaggedCborSerializable};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::certificates::{self, CertificateInfo};

// COSE header parameter for an X.509 certificate chain (RFC 9360).
const X5CHAIN: i64 = 33;

/// One account an identity service reports having linked to the signer.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ReportedIdentity
{
    #[serde(rename = "type")]
    pub identity_type: Option<String>,
    pub name: Option<String>,
    pub username: Option<String>,
    pub uri: Option<String>,
    pub method: Option<String>,
    pub provider_id: Option<String>,
    pub provider_name: Option<String>,

    /// When the service says it verified the account; not confirmed here.
    pub verified_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct IdentityClaim
{
    pub label: String,
    pub sig_type: Option<String>,

    /// Identity claims aggregation: the credential issuer (identity service) and issue date.
    pub issuer: Option<String>,
    pub valid_from: Option<String>,
    pub identities: Vec<ReportedIdentity>,

    /// X.509 identity: the identity signer's certificate, as carried in the signature.
    pub certificate: Option<CertificateInfo>,
}

/// Decode every `cawg.identity` assertion among the given (active-manifest) assertions.
pub fn identity_claims(assertions: &[Value]) -> Vec<IdentityClaim>
{
    assertions.iter().filter_map(|assertion|
    {
        let label = assertion.get("label")?.as_str()?;
        if label != "cawg.identity" && !label.starts_with("cawg.identity__")
        {
            return None;
        }

        let data = assertion.get("data");
        let sign1 = data.and_then(|d| d.get("signature")).and_then(Value::as_str)
            .and_then(|encoded| STANDARD.decode(encoded).ok())
            .and_then(|bytes| CoseSign1::from_tagged_slice(&bytes).or_else(|_| CoseSign1::from_slice(&bytes)).ok());
        let credential = sign1.as_ref()
            .and_then(|s| s.payload.as_deref())
            .and_then(|payload| serde_json::from_slice::<Value>(payload).ok());
        let subject = credential.as_ref().and_then(|c| c.get("credentialSubject"));

        Some(IdentityClaim
        {
            label: label.to_string(),
            sig_type: text(data.and_then(|d| d.get("signer_payload")).and_then(|p| p.get("sig_type"))),
            issuer: text(credential.as_ref().and_then(|c| c.get("issuer"))),
            valid_from: text(credential.as_ref().and_then(|c| c.get("validFrom"))),
            identities: subject.and_then(|s| s.get("verifiedIdentities")).and_then(Value::as_array)
                .map(|list| list.iter().map(reported_identity).collect())
                .unwrap_or_default(),
            certificate: sign1.as_ref().and_then(x5chain_leaf),
        })
    }).collect()
}

fn reported_identity(entry: &Value) -> ReportedIdentity
{
    let provider = entry.get("provider");

    ReportedIdentity
    {
        identity_type: text(entry.get("type")),
        name: text(entry.get("name")),
        username: text(entry.get("username")),
        uri: text(entry.get("uri")),
        method: text(entry.get("method")),
        provider_id: text(provider.and_then(|p| p.get("id"))),
        provider_name: text(provider.and_then(|p| p.get("name"))),
        verified_at: text(entry.get("verifiedAt")),
    }
}

/// The first certificate in `x5chain`, protected header first.
fn x5chain_leaf(sign1: &CoseSign1) -> Option<CertificateInfo>
{
    let headers = sign1.protected.header.rest.iter().chain(sign1.unprotected.rest.iter());
    let (_, value) = headers.into_iter().find(|(label, _)| *label == Label::Int(X5CHAIN))?;

    let der = match value
    {
        Cbor::Bytes(der) => der,
        Cbor::Array(items) => match items.first()? { Cbor::Bytes(der) => der, _ => return None },
        _ => return None,
    };

    certificates::decode_der(der)
}

fn text(value: Option<&Value>) -> Option<String>
{
    value?.as_str().filter(|s| !s.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests
{
    use super::*;
    use coset::CoseSign1Builder;
    use serde_json::json;

    fn identity_assertion(sign1: CoseSign1, sig_type: &str) -> Value
    {
        let bytes = sign1.to_tagged_vec().unwrap();
        json!({ "label": "cawg.identity", "data": {
            "signer_payload": { "sig_type": sig_type, "referenced_assertions": [] },
            "signature": STANDARD.encode(bytes)
        } })
    }

    #[test]
    fn decodes_reported_linked_accounts()
    {
        let credential = json!({ "issuer": "did:web:identity.example", "validFrom": "2025-04-09T22:46:13Z",
            "credentialSubject": { "verifiedIdentities": [{ "type": "cawg.social_media", "username": "someone",
                "uri": "https://social.example/someone", "method": "cawg.federated_login",
                "provider": { "id": "https://social.example", "name": "social" }, "verifiedAt": "2025-04-09T22:45:26Z" }] } });
        let sign1 = CoseSign1Builder::new().payload(serde_json::to_vec(&credential).unwrap()).build();
        let claims = identity_claims(&[identity_assertion(sign1, "cawg.identity_claims_aggregation"), json!({ "label": "c2pa.actions" })]);

        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].issuer.as_deref(), Some("did:web:identity.example"));
        assert_eq!(claims[0].identities[0].username.as_deref(), Some("someone"));
        assert_eq!(claims[0].identities[0].provider_name.as_deref(), Some("social"));
        assert_eq!(claims[0].certificate, None);
    }

    #[test]
    fn keeps_undecodable_claims_visible_without_inventing_content()
    {
        let claims = identity_claims(&[json!({ "label": "cawg.identity__1", "data": { "signature": "not base64!" } })]);

        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].sig_type, None);
        assert!(claims[0].identities.is_empty());
    }
}
