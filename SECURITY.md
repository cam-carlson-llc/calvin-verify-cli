# Security policy

`calverify` is used to make decisions about media integrity, so we take reports about it seriously.

## Reporting a vulnerability

Please **do not open a public issue** for security problems.

Report them privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. You'll get an acknowledgement within 5 business days.

Useful things to include:

- the `calverify --version` output and your platform
- a sample file or steps that reproduce the problem
- what you expected the result to be

Examples of what counts: a file that is reported as `VERIFIED_INTACT` when its C2PA record does not actually match it, a crash or hang caused by a crafted file, or anything that makes `calverify` write outside the paths you gave it.

## Supported versions

Only the latest release receives fixes.

## Verifying releases

Release binaries are built by GitHub Actions from a tagged commit. Each one has a `.sha256` checksum and a signed build provenance attestation. See the README for how to check both.
