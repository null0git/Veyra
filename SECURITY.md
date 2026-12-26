# Security Policy

## Reporting Vulnerabilities

Please report suspected security issues privately rather than opening a public issue.

## Security Guarantees

- Local-only gameplay requires no cloud account or internet access.
- Every pairing session rotates a 6-digit PIN and issues a random 32-bit session token checked on every UDP input frame.
- Imported themes and profiles are validated as pure JSON data — arbitrary code execution from layouts or themes is forbidden.
- Android release keystores are restored exclusively from GitHub Actions encrypted secrets and never committed to git.
