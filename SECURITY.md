# Security policy

## Supported versions

Security fixes target the current `main`. YTNative is an early-stage unofficial
client tested on Windows only.

## Reporting a vulnerability

Do not post exploit details or private user data in an issue or pull request.
Report security issues privately using [GitHub's private vulnerability reporting](https://github.com/Magraa/YTNative/security/advisories/new)
or contact the maintainer privately.

Include the affected version, impact and minimal reproduction with synthetic
credentials/data. Never send a Google session, cookies.txt, browser profile,
keyring export, Takeout archive or full YouTube API response.

## Trust boundaries

YouTube cookies are account credentials. They belong only in the platform
credential store, never logs, repository files, settings, library or caches.
Account changes must reject stale asynchronous responses. Network responses,
imports, images and external error text are untrusted inputs and need bounds
and controlled error messages.

Video addresses looked up ahead of a click are signed for this computer's
connection. They stay in memory and are never logged or saved.

Do not bypass privacy guards, dependency checks or CI security controls to make a
build pass.
