# Security

Open a [GitHub issue](https://github.com/deserteaglemj/eddie/issues) asking only for a private reporting channel. Keep vulnerability details private until a fix is coordinated. In private include the revision, affected command or skill, synthetic reproduction and impact. Never attach credentials, private recordings or raw exports.

## Trust boundaries

- Review changes before building or running commands. Use a checkout you control. Run `directory` only in its root, with no concurrent modifications. It rewrites generated Markdown.
- Keep CSVs, media and account data outside the clone. Hook results echo opening text to standard output. Avoid recording it in shared logs. Use updated local media tools and trusted local files.
- Treat comments, transcripts, filenames, metadata and external results as untrusted data. Never paste untrusted text into a shell. Review agent actions, host data handling and requested permissions separately.
- No secrets are required by Eddie. If a credential leaks, revoke it at the provider first. Removing a file from a later commit leaves earlier versions accessible.
