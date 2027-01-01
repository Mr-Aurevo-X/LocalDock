# Security policy — PC Command | Dev

## Supported versions

Only the latest release on <https://github.com/MrAurevo/Hub-Dev/releases/latest> receives
security fixes. Please check that a problem still exists there before reporting it.

## Reporting a vulnerability

Please report security problems **privately**, never in a public issue, pull request or Discord
message:

1. Open <https://github.com/MrAurevo/Hub-Dev/security/advisories/new>
   (repository → **Security** tab → **Report a vulnerability**).
2. Describe the problem, the PC Command | Dev version, your Windows version and the steps to reproduce.
   A proof of concept helps, but please do not include other people's data.

What to expect: PC Command | Dev is a free project maintained by one person in their spare time. You
will get an answer as soon as possible, usually within a few days. Fixes ship as a new release,
credited to you in the release notes if you wish. There is no bug bounty.

## Scope

In scope, for example:

- anything that lets a web page, another machine or a non-local process start, stop or change
  apps in PC Command | Dev;
- PC Command | Dev starting a command or folder outside the trusted roots you added;
- PC Command | Dev opening a network port or sending data other than what [`PRIVACY.md`](PRIVACY.md)
  describes;
- a tampered `apps.json` leading to code execution beyond the commands it lists.

Out of scope: the dev servers you register (they are your own programs), problems that need an
attacker who already runs code as your Windows user, and the SmartScreen warning on unsigned
builds.

How PC Command | Dev is designed to stay local: [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md).
