# Security Policy

## Supported Versions

We release patches for security vulnerabilities for the latest major version.

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

**Please do not open a public GitHub issue for security vulnerabilities.**

Instead, please report security vulnerabilities to:

- Email: security@obsflow.dev (or open a private security advisory on GitHub)

We ask that you:

1. **Do not** publicly disclose the vulnerability until a fix is released
2. Provide enough detail to reproduce the issue
3. Allow us 90 days to address the issue before public disclosure

We will:

- Acknowledge receipt within 48 hours
- Provide a detailed response within 7 days
- Release a fix as soon as possible
- Credit you in the security advisory (unless you prefer to remain anonymous)

## Security Best Practices

When deploying ObsFlow in production:

- Run as a non-root user
- Use TLS for all network inputs and outputs (HTTP input, HTTP output)
- Restrict file system access for the file input and output adapters
- Enable config validation with `--dry-run` before deploying changes
- Monitor the metrics endpoint for anomalies
- Use Kubernetes secrets for sensitive configuration
- Implement network policies to restrict inter-pod communication