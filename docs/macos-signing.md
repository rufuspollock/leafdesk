# Signing and notarizing the Mac app

Without a Developer ID signature and Apple notarization, macOS blocks Leafdesk on first launch. Since macOS 15 (Sequoia), Control-click → Open no longer works around it: people must go to System Settings → Privacy & Security → Open Anyway ([Apple](https://developer.apple.com/news/?id=saqachfa), [support](https://support.apple.com/en-us/102445)). Signing and notarizing removes that step.

The pipeline is already in place and waits only for credentials. The steps below are for Rufus ("you") to do; an agent must not enrol, pay, accept Apple's terms or handle the credentials. Work is tracked in Beads under leaf-m4n.

## What the pipeline does

- `scripts/package-macos.sh` builds `dist/Leafdesk.app` and gives it an ad-hoc signature with the hardened runtime. Local runs and the CI launch probe therefore run under the same runtime rules as a notarized release.
- `scripts/macos-dmg.sh MODE dist/Leafdesk.app arm64 dist` makes and checks the disk image. Mode `preview` and mode `unsigned` sign ad-hoc. Mode `release` does the full sequence:
  1. Decode the certificate into a throwaway keychain.
  2. Sign the app with Developer ID, the hardened runtime (`--options runtime`) and a secure timestamp.
  3. Sign the DMG.
  4. Submit it with `xcrun notarytool submit --wait`, authenticated with an App Store Connect API key.
  5. Staple the ticket to the DMG.
  6. Check the result with `spctl` (Gatekeeper's own assessment).
  7. Delete the keychain and key files.
- `.github/workflows/release.yml`: a `v*` tag runs `release` mode if the `macos-release` environment holds the secrets below. Without them it runs `unsigned` mode and the run shows a warning.
- `scripts/check-apple-credentials.sh` checks the five values without signing or uploading anything.

No entitlements file is needed. WKWebView runs its JavaScript out of process, and GPUI's Metal needs no entitlement. The hardened-runtime launch test below confirms this. Add `com.apple.security.cs.allow-jit` only if a future build runs JavaScript in-process. A DMG is the right container: unlike a zip it can be stapled, and unlike a `.pkg` it needs no Developer ID Installer certificate. Only the DMG carries the stapled ticket; after the app is dragged to Applications, its first launch looks the ticket up online. Stapling the app as well (one more notarization round) would make it open offline; it is not worth it yet.

## Steps for Rufus (human only)

1. **Choose the account.** Recommended: enrol **Datopian** as an organization (reasoning below). The quicker alternative is an individual account in your own name.
2. **D-U-N-S number** (organization only). Look up Datopian's number, or request one, free, through [Apple's D-U-N-S lookup](https://developer.apple.com/support/D-U-N-S/). Allow up to about 7 business days for Apple to see it.
3. **Enrol and pay** at [developer.apple.com/programs/enroll](https://developer.apple.com/programs/enroll/). It costs US$99 a year, or the local equivalent, and renews yearly.
   - Organizations need a legal entity (no trading names), your authority to bind it, an email address on the company domain (`@datopian.com`), and a public website on that domain.
   - Apple verifies the organization before you can pay.
4. **Create the Developer ID Application certificate.** Only the Account Holder can do this: the person who enrolled, which for Datopian would be you. Do every part on the same Mac, because the private key is created there.
   - In Keychain Access, choose Keychain Access → Certificate Assistant → Request a Certificate from a Certificate Authority. Enter your email, choose "Saved to disk", and save the request.
   - At [Certificates](https://developer.apple.com/account/resources/certificates/add), choose *Developer ID Application*, profile type *G2 Sub-CA*, and upload the request.
   - Download the certificate and double-click it, so it lands in the **login** keychain.
   - In Keychain Access, open login → My Certificates, select the "Developer ID Application: …" row (its private key sits under it) and choose File → Export Items. Pick "Personal Information Exchange (.p12)", save as `developer-id.p12`, set a strong export password, then give your Mac login password when asked.
   - If .p12 is greyed out, the certificate is not in the login keychain or you selected only the key. `scripts/check-apple-credentials.sh` (step 7) catches a .p12 without its key.
   - You do not need a Developer ID Installer certificate; that is only for `.pkg` files.
5. **Create the notary API key.**
   - In [App Store Connect → Users and Access → Integrations → Team Keys](https://appstoreconnect.apple.com/access/integrations/api), request API access once if asked.
   - Generate a key named "Leafdesk notarization" with the **Developer** role.
   - Download `AuthKey_XXXXXXXXXX.p8`. Apple lets you download it only once.
   - Note the Key ID and the Issuer ID shown on that page.
6. **Store the five secrets** (table below) in dotenvx. Run this in your own terminal, not through an AI chat. `read -rs` keeps the password out of shell history:

   ```bash
   cd ~/src/rufuspollock/secrets && git pull
   dotenvx set APPLE_DEVELOPER_ID_P12_BASE64 "$(base64 -i ~/Downloads/developer-id.p12)"
   read -rs pw && dotenvx set APPLE_DEVELOPER_ID_P12_PASSWORD "$pw"; unset pw
   dotenvx set APPLE_NOTARY_KEY_BASE64 "$(base64 -i ~/Downloads/AuthKey_XXXXXXXXXX.p8)"
   dotenvx set APPLE_NOTARY_KEY_ID XXXXXXXXXX
   dotenvx set APPLE_NOTARY_ISSUER_ID 'issuer-uuid'
   git add .env && git commit -m "add Apple signing credentials for Leafdesk" && git push
   ```

   Then delete the downloaded `.p12` and `.p8`, or keep them only in your password manager.
7. **Check the credentials.** This needs Xcode or its command-line tools, for `xcrun notarytool`:

   ```bash
   dotenvx run --quiet --strict -f ~/src/rufuspollock/secrets/.env -- scripts/check-apple-credentials.sh
   ```

8. **Copy them into the GitHub `macos-release` environment.** The environment exists but is open to any branch. First, in the repository's Settings → Environments → macos-release, set Deployment branches and tags to "Selected", add the tag rule `v*`, and optionally add yourself as a required reviewer. Then pipe each value from dotenvx to `gh` without printing it:

   ```bash
   for name in APPLE_DEVELOPER_ID_P12_BASE64 APPLE_DEVELOPER_ID_P12_PASSWORD APPLE_NOTARY_KEY_BASE64 APPLE_NOTARY_KEY_ID APPLE_NOTARY_ISSUER_ID; do
     dotenvx get "$name" -f ~/src/rufuspollock/secrets/.env | gh secret set "$name" --env macos-release --repo rufuspollock/leafdesk
   done
   ```

9. **Release.** Push a `vX.Y.Z` tag. The macOS job signs, notarizes and staples the image. To sign a build locally instead:

   ```bash
   scripts/package-macos.sh
   dotenvx run --quiet --strict -f ~/src/rufuspollock/secrets/.env -- scripts/macos-dmg.sh release dist/Leafdesk.app arm64 dist
   ```

   A local run briefly puts the passwords on the command line of `security` and adds a temporary keychain to your search list; the script removes it on exit. If the run is killed hard, reset the list with `security list-keychains -d user -s ~/Library/Keychains/login.keychain-db`. CI runners are throwaway, so this matters only locally.

## Secrets

| Name | What it is | Where |
| --- | --- | --- |
| `APPLE_DEVELOPER_ID_P12_BASE64` | Developer ID Application certificate and private key, as a base64 `.p12` | dotenvx and GitHub `macos-release` |
| `APPLE_DEVELOPER_ID_P12_PASSWORD` | Password chosen when exporting the `.p12` | dotenvx and GitHub `macos-release` |
| `APPLE_NOTARY_KEY_BASE64` | App Store Connect Team API key, as a base64 `.p8` | dotenvx and GitHub `macos-release` |
| `APPLE_NOTARY_KEY_ID` | That key's 10-character Key ID | dotenvx and GitHub `macos-release` |
| `APPLE_NOTARY_ISSUER_ID` | The account's Issuer ID (UUID) | dotenvx and GitHub `macos-release` |

The names match the workflow, so local and CI runs read the same variables. They predate the `SERVICE_PURPOSE_TYPE` naming convention and are kept as they are. If the account is Datopian's, the certificate can also sign other Datopian apps. In that case these secrets could later move to a shared company store.

## Personal or Datopian?

Recommendation: **Datopian, as an organization.**

- The fee is the same either way.
- An organization account can add Admins and keep working as staff change. Converting an individual account to an organization later is not self-serve; it goes through Apple Developer Support.
- Changing team later means a new Team ID in the signature, and macOS may then ask users again for permissions they had already granted.
- macOS shows the signer as "Datopian Ltd" rather than "Rufus Pollock". Few users ever see that name.
- The cost is about one to two weeks for the D-U-N-S number and Apple's verification, against a day or two for an individual account.

Choose an individual account only if a signed build is needed within the week.

If membership lapses, apps already signed and notarized keep opening. New releases cannot be signed or notarized until it is renewed ([Apple](https://developer.apple.com/support/developer-id)).

## Windows, for later

Unsigned Windows downloads get a SmartScreen "Run anyway" warning. Since 2024, even EV certificates no longer skip it: reputation builds over time ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)).

The cheapest route is Azure **Artifact Signing**, formerly Trusted Signing:
- It costs from about US$9.99 a month and needs a paid Azure subscription.
- Organizations in the UK, EU and other listed countries are eligible. Individuals are eligible only in the US and Canada, so Datopian would need to be the applicant.
- Validation takes 1 to 30 business days.
- It signs from GitHub Actions with `azure/artifact-signing-action` ([FAQ](https://learn.microsoft.com/en-us/azure/artifact-signing/faq), [quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)).

An OV certificate from a CA costs roughly US$220–550 a year and needs a hardware or cloud key. Windows publishing is parked in the roadmap, so this waits until then.
