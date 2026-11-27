# Estrategia de empaquetado y publicación

Diseño pendiente de implementación, coste y licencia. Tauri 2 bundles desktop; Linux system packages may require WebKitGTK / app indicator libraries. Test clean installation and removal for each format.

| OS | Formato de referencia | Riesgo/validación |
|---|---|---|
| Windows | MSI (WiX) y NSIS | signing Authenticode/timestamp; install per-user, upgrade/uninstall, SmartScreen reputation; native APIs/VC runtime if needed |
| Linux | AppImage, DEB, RPM | AppImage system WebKitGTK dependency realities; DEB/RPM dependency metadata/distros; desktop integration, X11/Wayland, policy; separate target architecture |
| macOS | `.app` bundle in DMG, x86_64 and arm64 builds | Developer ID signing, hardened runtime/notarization/notary ticket; universal binary only if each native dependency supports both |
| CLI/Probe | separate versioned binaries/packages | architecture/libc contract; signatures/checksums; install not needing root for execution |

## Actualización, integridad y release

V1 no auto-updater until signed manifest, TLS policy, rollback/revocation, install permissions and failure recovery reviewed. GitHub Releases with version/tag, SBOM (CycloneDX/SPDX), checksums signed, build provenance/attestation; reproducible build goal measured per OS with WebView/toolchain entitlements; not guaranteed by GitHub Actions alone. Pin actions by commit SHA, protected environments and release signing secrets outside logs. macOS notarization and Windows signing may incur account/certificate costs; confirm current fees and organization requirements before budget. Linux signing trust paths vary by distro.

## Licencias

MIT vs Apache-2.0 vs dual license remain OPEN. MIT simpler; Apache-2.0 includes express patent grant and NOTICE/change requirements. Dual licensing has operational/legal overhead and needs contributor agreement/IP ownership strategy; it is not inherently better. No definitive selection without explicit approval. Publish Third Party Notices and dependency/license SBOM; review GPL/LGPL/MPL and bundled C components, icons/fonts, data/catalog and tool binaries separately.

## Source URLs

[Tauri bundle](https://v2.tauri.app/distribute/), [MSIX/signing docs](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview), [Apple notarization](https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution), [GitHub attestations](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations), [SPDX](https://spdx.dev/).
