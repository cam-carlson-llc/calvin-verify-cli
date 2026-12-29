// verifier-cli/src/human.rs

use std::io::{self, Write};

use anstyle::{AnsiColor, Style};

use verifier_core::copy::{self, Catalog};
use verifier_core::{Certificates, CheckOutcome, EvidenceCategory, EvidenceScope, HistoryRecord, HistoryRelationship, IdentityClaim, PolicyOutcome, Validation, ValidationEvidence, VerificationResult, VerificationStatus};

// Matches the UI's report exports: later records stay in the manifest report.
const HISTORY_LIMIT: usize = 3;

const UNRECOGNIZED_SIGNER: &str = "signingCredential.untrusted";

const DIM: Style = Style::new().dimmed();

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Detail
{
    /// One line per file, plus the cause when a check failed.
    Brief,

    /// Brief, plus what the result means and who signed: for a single file.
    Explained,

    /// Everything the verifier reports.
    Full,
}

#[derive(Copy, Clone, Debug)]
pub struct View
{
    pub detail: Detail,

    /// Signers were compared with a list the user supplied.
    pub has_trust_list: bool,
}

pub fn write_result(
    writer: &mut dyn Write,
    path: &str,
    result: &VerificationResult,
    view: View,
) -> io::Result<()>
{
    write_heading(writer, path, &result.status)?;

    // Names and titles come from the file, so they are cleaned before reaching a terminal.
    let mut body = Vec::new();
    match view.detail
    {
        Detail::Brief =>
        {
            write_cause(&mut body, result)?;
            if view.has_trust_list
            {
                write_list_match(&mut body, "    ", result)?;
            }
        }
        Detail::Explained => write_explanation(&mut body, result, view)?,
        Detail::Full => write_details(&mut body, path, result, view)?,
    }
    writer.write_all(without_control_characters(&String::from_utf8_lossy(&body)).as_bytes())?;

    if view.detail == Detail::Explained && result.validation.is_some()
    {
        writeln!(writer, "  {DIM}Add --verbose for the full record.{DIM:#}")?;
    }

    Ok(())
}

fn write_heading(writer: &mut dyn Write, path: &str, status: &VerificationStatus) -> io::Result<()>
{
    let (symbol, style) = match status
    {
        VerificationStatus::VerifiedIntact => ("✓", AnsiColor::Green.on_default()),
        VerificationStatus::Tampered => ("✗", AnsiColor::Red.on_default().bold()),
        VerificationStatus::Unsigned => ("-", DIM),
        VerificationStatus::Unverifiable | VerificationStatus::Unsupported => ("?", AnsiColor::Yellow.on_default()),
    };
    let badge = &copy::en().status.get(status).badge;

    writeln!(writer, "{style}{symbol} {badge:<20}{style:#} {}", without_control_characters(path).replace('\n', " "))
}

fn without_control_characters(text: &str) -> String
{
    text.chars()
        .map(|c| if c.is_control() && c != '\n' { char::REPLACEMENT_CHARACTER } else { c })
        .collect()
}

fn write_cause<W: Write>(writer: &mut W, result: &VerificationResult) -> io::Result<()>
{
    let copy = copy::en();

    match result.status
    {
        VerificationStatus::Tampered => {}
        VerificationStatus::Unverifiable =>
        {
            if let Some(reason) = &result.reason
            {
                writeln!(writer, "    {}", copy.reason(reason))?;
            }
        }
        _ => return Ok(()),
    }

    let failures = result.validation.iter().flat_map(|v| &v.evidence)
        .filter(|e| e.category == EvidenceCategory::Failure && e.code != UNRECOGNIZED_SIGNER);

    for failure in failures
    {
        writeln!(writer, "    {}", describe_note(copy, failure))?;
    }

    Ok(())
}

fn write_explanation<W: Write>(writer: &mut W, result: &VerificationResult, view: View) -> io::Result<()>
{
    let copy = copy::en();

    writeln!(writer, "  {}", copy.status.get(&result.status).line)?;
    write_cause(writer, result)?;

    if let Some(signer) = &result.signer
    {
        let h = &copy.history;
        let fields = [(&h.signer, &signer.common_name), (&h.issuer, &signer.issuer), (&h.signing_time, &signer.time)];
        for (label, value) in fields
        {
            if let Some(value) = value
            {
                writeln!(writer, "  {}: {}", label, value)?;
            }
        }
    }

    if view.has_trust_list
    {
        write_list_match(writer, "  ", result)?;
    }
    else if let Some(validation) = &result.validation
    {
        writeln!(writer, "  {}: {}", copy.inspection.credential, copy.policy(validation.checks.credential))?;
    }

    Ok(())
}

fn write_details<W: Write>(
    writer: &mut W,
    path: &str,
    result: &VerificationResult,
    view: View,
) -> io::Result<()>
{
    let copy = copy::en();

    writeln!(writer, "  Info:    {}", copy.result_context.get(&result.status))?;

    if let Some(reason) = &result.reason
    {
        writeln!(writer, "  Reason:  {}", copy.reason(reason))?;
    }

    writeln!(writer, "  Bytes:   {}", result.byte_length)?;

    if let Some(mt) = &result.media_type
    {
        writeln!(writer, "  Media:   {}", mt)?;
    }

    if let Some(validation) = &result.validation
    {
        write_validation(writer, copy, validation, result, view)?;

        if let Some(certificates) = &result.certificates
        {
            write_certificates(writer, copy, certificates)?;
        }

        if !result.identities.is_empty()
        {
            write_identities(writer, copy, &result.identities)?;
        }

        write_history(writer, copy, path, &result.history, &result.status)?;
    }

    writeln!(writer)?;
    Ok(())
}

/// Explicit SDK results only; an unreported check is shown as such, never inferred.
fn write_validation<W: Write>(
    writer: &mut W,
    copy: &Catalog,
    validation: &Validation,
    result: &VerificationResult,
    view: View,
) -> io::Result<()>
{
    let c = &copy.inspection;
    let checks = &validation.checks;

    writeln!(writer, "  {}:", c.details)?;
    writeln!(writer, "    {}: {}", c.binding, copy.binding(checks.binding))?;
    writeln!(writer, "    {}: {}", c.signature, copy.check(checks.signature))?;
    if view.has_trust_list
    {
        write_list_match(writer, "    ", result)?;
    }
    else
    {
        writeln!(writer, "    {}: {}", c.credential, copy.policy(checks.credential))?;
    }
    writeln!(writer, "    {}: {}", c.timestamp, copy.timestamp(checks.timestamp, checks.timestamp_authority))?;
    writeln!(writer, "    {}", c.sdk_basis)?;

    // The SDK doesn't know about the list, so its note is wrong for a listed signer.
    let was_compared = view.has_trust_list && checks.signature == CheckOutcome::Passed;
    let is_listed = was_compared && checks.credential == PolicyOutcome::Recognized;
    let is_signer_note = |e: &ValidationEvidence| e.code == UNRECOGNIZED_SIGNER && e.scope == EvidenceScope::Active;
    let notes: Vec<_> = validation.evidence.iter()
        .filter(|e| e.category != EvidenceCategory::Success)
        .filter(|e| !(is_listed && is_signer_note(e)))
        .collect();

    if notes.is_empty()
    {
        if matches!(result.status, VerificationStatus::Tampered | VerificationStatus::Unverifiable)
        {
            writeln!(writer, "    {}", c.no_findings)?;
        }
        return Ok(());
    }

    for note in notes
    {
        let is_unlisted_note = was_compared && is_signer_note(note);
        let description = if is_unlisted_note { copy.trust_list.not_listed_note.clone() } else { describe_note(copy, note) };
        writeln!(writer, "    - {} [{}]", description, note.code)?;

        if let Some(location) = &note.location
        {
            writeln!(writer, "      {}", location)?;
        }
    }

    Ok(())
}

/// Whether the signer is on the user's list, which is only compared when the signature is valid.
fn write_list_match<W: Write>(writer: &mut W, indent: &str, result: &VerificationResult) -> io::Result<()>
{
    let Some(Validation { checks, .. }) = &result.validation else { return Ok(()) };

    let copy = copy::en();
    let c = &copy.trust_list;
    let outcome: &str = match (checks.signature, checks.credential)
    {
        (CheckOutcome::Passed, PolicyOutcome::Recognized) => &c.listed,
        (CheckOutcome::Passed, PolicyOutcome::NotAccepted) => &c.not_listed,
        (CheckOutcome::Passed, other) => copy.policy(other),
        _ => &c.not_compared,
    };

    writeln!(writer, "{}{}: {}", indent, c.heading, outcome)
}

fn describe_note(copy: &Catalog, note: &ValidationEvidence) -> String
{
    let c = &copy.inspection;
    let heading = match (note.code.as_str(), note.scope)
    {
        (UNRECOGNIZED_SIGNER, _) => &c.trust_note,
        ("assertion.dataHash.mismatch" | "assertion.bmffHash.mismatch" | "assertion.boxesHash.mismatch", _) => &c.hash_check,
        (_, EvidenceScope::Active) => &c.active_record,
        (_, EvidenceScope::Ingredient) => &c.ingredient_record,
        (_, EvidenceScope::Unscoped) => &c.sdk_report,
    };
    let message = c.messages.get(&note.code).or(note.explanation.as_ref()).unwrap_or(&note.code);

    format!("{}: {}", heading, message)
}

/// Supplied chain facts only; acceptance is reported under validation details.
fn write_certificates<W: Write>(
    writer: &mut W,
    copy: &Catalog,
    certificates: &Certificates,
) -> io::Result<()>
{
    let c = &copy.certificates;

    writeln!(writer, "  {} ({}):", c.heading, certificates.chain.len())?;
    writeln!(writer, "    {}", c.note)?;

    for (index, cert) in certificates.chain.iter().enumerate()
    {
        let role = if index == 0 { &c.signing_certificate } else { &c.issuing_certificate };
        writeln!(writer, "    {}. {}: {}", index + 1, role, cert.subject)?;
        writeln!(writer, "       {}: {}", c.issuer, cert.issuer)?;
        writeln!(writer, "       {}: {}", c.valid_from, cert.not_before)?;
        writeln!(writer, "       {}: {}", c.valid_until, cert.not_after)?;
    }

    Ok(())
}

/// Decoded identity content, never confirmed by this verifier.
fn write_identities<W: Write>(
    writer: &mut W,
    copy: &Catalog,
    claims: &[IdentityClaim],
) -> io::Result<()>
{
    let c = &copy.identity;

    writeln!(writer, "  {} ({}):", c.heading, c.reported)?;
    writeln!(writer, "    {}", c.note)?;

    for (index, claim) in claims.iter().enumerate()
    {
        if let Some(cert) = &claim.certificate
        {
            let name = cert.common_name.as_deref().unwrap_or(&cert.subject);
            writeln!(writer, "    {}. {}", index + 1, c.certificate_identity)?;
            writeln!(writer, "       {}: {}", c.signed_by, name)?;
            if let Some(org) = &cert.organization
            {
                writeln!(writer, "       {}: {}", copy.certificates.organization, org)?;
            }
            continue;
        }

        if claim.issuer.is_none() && claim.identities.is_empty()
        {
            writeln!(writer, "    {}. {}: {}", index + 1, c.other_claim, c.unreadable)?;
            continue;
        }

        writeln!(writer, "    {}. {}", index + 1, c.linked_accounts)?;
        for (label, value) in [(&c.service, &claim.issuer), (&c.issued, &claim.valid_from)]
        {
            if let Some(value) = value
            {
                writeln!(writer, "       {}: {}", label, value)?;
            }
        }

        for identity in &claim.identities
        {
            let who = identity.name.as_ref().or(identity.username.as_ref()).map(String::as_str).unwrap_or("");
            let provider = identity.provider_name.as_ref().or(identity.provider_id.as_ref());
            let account = match provider { Some(p) => format!("{}: {}", p, who), None => who.to_string() };
            let uri = identity.uri.as_ref().map(|u| format!(" ({})", u)).unwrap_or_default();

            writeln!(writer, "       {}: {}{}", c.account, account, uri)?;
            if let Some(at) = &identity.verified_at
            {
                writeln!(writer, "         {}: {}", c.verified_at, at)?;
            }
        }
    }

    Ok(())
}

/// Linked records as reported; position does not establish when events occurred.
fn write_history<W: Write>(
    writer: &mut W,
    copy: &Catalog,
    path: &str,
    history: &[HistoryRecord],
    status: &VerificationStatus,
) -> io::Result<()>
{
    let h = &copy.history;

    if history.is_empty()
    {
        writeln!(writer, "  {}: {}", h.heading, h.empty)?;
        return Ok(());
    }

    writeln!(writer, "  {} ({} of {}):", h.heading, history.len().min(HISTORY_LIMIT), history.len())?;

    if *status != VerificationStatus::VerifiedIntact
    {
        writeln!(writer, "    {}", h.invalid_note)?;
    }

    for (index, entry) in history.iter().take(HISTORY_LIMIT).enumerate()
    {
        let fallback = if entry.relationship == HistoryRelationship::Current { path } else { &h.untitled };
        let title = entry.title.as_deref().unwrap_or(fallback);
        writeln!(writer, "    {}. {}: {}", index + 1, copy.relationship(entry.relationship, entry.available), title)?;
        writeln!(writer, "       {}: {}", h.signer, entry.signer.as_deref().unwrap_or(&h.unknown_signer))?;

        let optional = [(&h.issuer, &entry.issuer), (&h.signing_time, &entry.signing_time), (&h.tool, &entry.recording_tool)];
        for (label, value) in optional
        {
            if let Some(value) = value
            {
                writeln!(writer, "       {}: {}", label, value)?;
            }
        }

        if entry.actions.is_empty()
        {
            writeln!(writer, "       {}", h.no_actions)?;
            continue;
        }

        let actions: Vec<String> = entry.actions.iter().map(|action|
        {
            match &action.when
            {
                Some(when) => format!("{} ({})", copy.action(&action.code), when),
                None => copy.action(&action.code).to_string(),
            }
        }).collect();
        writeln!(writer, "       {}: {}", h.recorded_actions, actions.join(", "))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn text_from_a_file_cannot_send_terminal_commands()
    {
        assert_eq!(without_control_characters("a\u{1b}[2Jb\nc\r"), "a\u{fffd}[2Jb\nc\u{fffd}");
    }
}
