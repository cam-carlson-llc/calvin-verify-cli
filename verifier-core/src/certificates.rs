// verifier-core/src/certificates.rs
//
// The signer's certificate chain as supplied in the signature, decoded into
// reported facts. Listed validity dates are what each certificate states; whether
// the validator accepted the credential is reported separately in `validation`.

use serde::{Deserialize, Serialize};
use x509_parser::certificate::X509Certificate;
use x509_parser::parse_x509_certificate;
use x509_parser::pem::Pem;
use x509_parser::time::ASN1Time;
use x509_parser::x509::{AttributeTypeAndValue, X509Name};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CertificateInfo
{
    pub subject: String,
    pub issuer: String,

    /// Named attributes read from the distinguished names above, when present.
    pub common_name: Option<String>,
    pub organization: Option<String>,
    pub issuer_common_name: Option<String>,

    pub serial_number: String,
    pub not_before: String,
    pub not_after: String,
    pub is_ca: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Certificates
{
    /// Supplied order: the signing certificate first, then its issuers.
    pub chain: Vec<CertificateInfo>,
}

/// `None` when no certificate in the chain can be decoded.
pub fn certificate_chain(pem: &str) -> Option<Certificates>
{
    let chain: Vec<CertificateInfo> = Pem::iter_from_buffer(pem.as_bytes())
        .filter_map(Result::ok)
        .filter_map(|block| block.parse_x509().ok().map(|cert| certificate_info(&cert)))
        .collect();

    (!chain.is_empty()).then_some(Certificates { chain })
}

/// A single DER certificate, e.g. one carried in a COSE `x5chain` header.
pub fn decode_der(der: &[u8]) -> Option<CertificateInfo>
{
    parse_x509_certificate(der).ok().map(|(_, cert)| certificate_info(&cert))
}

fn certificate_info(cert: &X509Certificate) -> CertificateInfo
{
    CertificateInfo
    {
        subject: cert.subject().to_string(),
        issuer: cert.issuer().to_string(),
        common_name: first(cert.subject(), X509Name::iter_common_name),
        organization: first(cert.subject(), X509Name::iter_organization),
        issuer_common_name: first(cert.issuer(), X509Name::iter_common_name),
        // Decimal, matching the SDK's `signer.cert_serial_number`.
        serial_number: cert.tbs_certificate.serial.to_string(),
        not_before: rfc3339(cert.validity().not_before),
        not_after: rfc3339(cert.validity().not_after),
        is_ca: cert.is_ca(),
    }
}

fn first<'a, I>(name: &'a X509Name<'a>, attributes: fn(&'a X509Name<'a>) -> I) -> Option<String>
where
    I: Iterator<Item = &'a AttributeTypeAndValue<'a>>,
{
    attributes(name).find_map(|a| a.as_str().ok()).map(str::to_string)
}

fn rfc3339(time: ASN1Time) -> String
{
    let t = time.to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year(), t.month() as u8, t.day(), t.hour(), t.minute(), t.second()
    )
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn undecodable_chains_are_absent_not_invented()
    {
        assert_eq!(certificate_chain(""), None);
        assert_eq!(certificate_chain("-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n"), None);
    }
}
