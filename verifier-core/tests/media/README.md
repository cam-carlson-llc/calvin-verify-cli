# Signed test media

Small files signed with the C2PA Rust SDK and a throwaway test certificate, so each supported
JPEG, HEIC, AVIF, MP4, MOV and M4A path is tested against a real record. The images and sound are
generated patterns. The signing key was not kept.

`unsigned.jpg` is the same picture as `signed.jpg` without a record. `scripts/bootstrap_fixtures.sh` makes the
tampered, truncated and other damaged versions from `signed.jpg`.

`trust_list/` holds what the trust list tests need:

- `test-root.pem` and `test-signer.pem` are the certificates that signed the files above.
- `misissued.jpg` is signed with a certificate that another signer, not a CA, issued. That signer's
  own certificate comes from `misissued-root.pem`, so listing the root must not cover this file.

`hostile/misleading-text.jpg` has a valid record whose title and tool names contain line breaks, a made-up result line and
terminal commands. It checks that a file can't add lines to a report.
