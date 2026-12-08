# Security

## Threat model

Ekran draws what an AI agent (or a script) sends it. **A payload is untrusted
data**, and Ekran treats it that way:

- It never executes anything from a payload: no scripts, no shell commands,
  no expression evaluation beyond the A2UI data-binding rules.
- It never fetches from the network. Images load only from `data:` URIs or
  from folders the person running Ekran allowed with `--allow-dir`; paths that
  escape those folders (`..`, symlinks out) are refused.
- It reads no other files on behalf of a payload.
- Results go to stdout (CLI) or the MCP tool result; nothing is sent elsewhere.
- A window shows only what the payload contains; a button press returns the
  action the payload declared, nothing more.

Out of scope: an agent that is already allowed to run commands on your machine
can do harm without Ekran. Ekran's job is not to widen what a payload can do.

## Reporting a vulnerability

Please report privately through GitHub:
**Security → Report a vulnerability** on
<https://github.com/muskec06/ekran/security/advisories/new>.
Do not open a public issue for a vulnerability.

Include the Ekran version (`ekran --version`), your OS, and a payload or steps
that show the problem. You should get an answer within 7 days. Fixes are
released as a new version with a GitHub security advisory.

## Supported versions

Only the latest release gets security fixes while Ekran is below 1.0.
