// verifier-core/src/trust_list.rs
//
// A list of certificates the person running the check chose. Matching a signer to it is
// reported in `validation.credential` and never changes a status. The list isn't loaded into
// the SDK's reader, which would also use it for time services, and so for status.

use std::fmt;

use c2pa::crypto::cose::CertificateTrustPolicy;
use x509_parser::pem::Pem;

#[derive(Debug, Clone)]
pub struct TrustList
{
    policy: CertificateTrustPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustListError
{
    NoCertificates,

    /// Position in the file, counting from 1.
    UnreadableCertificate(usize),
}

impl fmt::Display for TrustListError
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        match self
        {
            TrustListError::NoCertificates => write!(f, "no PEM certificates found"),
            TrustListError::UnreadableCertificate(position) => write!(f, "certificate {position} can't be read"),
        }
    }
}

impl std::error::Error for TrustListError {}

impl TrustList
{
    /// Reads PEM certificates. Text around them is ignored, but an unreadable certificate is
    /// an error: skipping it would report its signers as unlisted.
    pub fn from_pem(pem: &[u8]) -> Result<Self, TrustListError>
    {
        let mut policy = CertificateTrustPolicy::default();
        let mut count = 0;

        for block in Pem::iter_from_buffer(pem)
        {
            count += 1;
            let unreadable = TrustListError::UnreadableCertificate(count);
            let block = block.map_err(|_| unreadable)?;
            let is_ca = block.parse_x509().map_err(|_| unreadable)?.is_ca();
            let certificate = encode_pem(&block.contents);

            // A CA certificate also covers the certificates it issued. Any other certificate
            // covers only itself, so its holder can't add signers to the list.
            let added = if is_ca
            {
                policy.add_user_trust_anchors(certificate.as_bytes())
            }
            else
            {
                policy.add_end_entity_credentials(certificate.as_bytes())
            };
            added.map_err(|_| unreadable)?;
        }

        if count == 0
        {
            return Err(TrustListError::NoCertificates);
        }

        Ok(TrustList { policy })
    }

    /// Whether the signer's certificate, first in this PEM chain, is listed or leads to a listed CA.
    pub(crate) fn covers(&self, chain: &str) -> bool
    {
        let Ok(chain) = Pem::iter_from_buffer(chain.as_bytes()).collect::<Result<Vec<_>, _>>() else { return false };
        let Some((signer, issuers)) = chain.split_first() else { return false };

        // The SDK doesn't check that issuers are CAs. Without this, anyone with a certificate
        // from a listed CA could issue more under any name.
        if !issuers.iter().all(|issuer| issuer.parse_x509().is_ok_and(|certificate| certificate.is_ca()))
        {
            return false;
        }

        let issuers: Vec<Vec<u8>> = issuers.iter().map(|issuer| issuer.contents.clone()).collect();
        self.policy.check_certificate_trust(&issuers, &signer.contents, None).is_ok()
    }
}

fn encode_pem(der: &[u8]) -> String
{
    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(der);
    let lines: Vec<&str> = encoded.as_bytes().chunks(64)
        .map(|line| std::str::from_utf8(line).expect("base64 is ASCII"))
        .collect();

    format!("-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n", lines.join("\n"))
}
