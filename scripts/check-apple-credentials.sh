#!/bin/bash
# Check the five Apple credentials without signing or uploading anything, and without printing them.
# Run it through dotenvx:
#   dotenvx run --quiet --strict -f ~/src/rufuspollock/secrets/.env -- scripts/check-apple-credentials.sh
# See docs/macos-signing.md.
set -euo pipefail

die() { echo "FAIL: $*" >&2; exit 1; }
for credential in APPLE_DEVELOPER_ID_P12_BASE64 APPLE_DEVELOPER_ID_P12_PASSWORD APPLE_NOTARY_KEY_BASE64 APPLE_NOTARY_KEY_ID APPLE_NOTARY_ISSUER_ID; do
    [[ -n ${!credential:-} ]] || die "$credential is not set."
done
[[ $APPLE_NOTARY_KEY_ID =~ ^[A-Z0-9]{10}$ ]] || die 'APPLE_NOTARY_KEY_ID should be the 10-character key ID.'
[[ $APPLE_NOTARY_ISSUER_ID =~ ^[A-Fa-f0-9-]{36}$ ]] || die 'APPLE_NOTARY_ISSUER_ID should be the issuer UUID.'

work=$(mktemp -d "${TMPDIR:-/tmp}/leafdesk-credentials.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
(
    umask 077
    printf '%s' "$APPLE_DEVELOPER_ID_P12_BASE64" | /usr/bin/base64 -D > "$work/identity.p12"
    printf '%s' "$APPLE_NOTARY_KEY_BASE64" | /usr/bin/base64 -D > "$work/notary.p8"
)

# The certificate: readable with the password, a Developer ID Application certificate, not expired.
/usr/bin/openssl pkcs12 -in "$work/identity.p12" -passin env:APPLE_DEVELOPER_ID_P12_PASSWORD -nokeys -clcerts -out "$work/cert.pem" 2>/dev/null \
    || die 'Cannot open the .p12 with APPLE_DEVELOPER_ID_P12_PASSWORD.'
# The most common export mistake is a certificate without its private key.
key=$(umask 077; /usr/bin/openssl pkcs12 -in "$work/identity.p12" -passin env:APPLE_DEVELOPER_ID_P12_PASSWORD -nocerts -nodes 2>/dev/null || true)
[[ $key == *"PRIVATE KEY"* ]] || die 'The .p12 has no private key: export the certificate together with its key (see docs/macos-signing.md).'
unset key
subject=$(/usr/bin/openssl x509 -in "$work/cert.pem" -noout -subject)
[[ $subject == *"Developer ID Application:"* ]] || die "The .p12 holds no Developer ID Application certificate ($subject)."
/usr/bin/openssl x509 -in "$work/cert.pem" -noout -checkend 2592000 >/dev/null || echo 'WARN: the certificate expires within 30 days.'
name=$(printf '%s' "$subject" | sed -E 's/.*CN ?= ?([^,/]*).*/\1/')
echo "OK: certificate $name, expires $(/usr/bin/openssl x509 -in "$work/cert.pem" -noout -enddate | cut -d= -f2)"

# The notary key: Apple accepts it (lists past submissions; uploads nothing).
grep -q 'BEGIN PRIVATE KEY' "$work/notary.p8" || die 'APPLE_NOTARY_KEY_BASE64 does not decode to a .p8 private key.'
xcrun notarytool history --key "$work/notary.p8" --key-id "$APPLE_NOTARY_KEY_ID" --issuer "$APPLE_NOTARY_ISSUER_ID" >/dev/null \
    || die 'Apple rejected the notary API key.'
echo 'OK: Apple accepts the notary API key.'
