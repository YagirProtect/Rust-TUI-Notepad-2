# Security and plugin trust

Lua plugins are trusted local code. They share one interpreter and may access files,
launch associated applications, change other plugins' shared APIs, and register commands.
They are not isolated from each other or from the user's account.

Instruction and time budgets interrupt ordinary Lua loops. They cannot interrupt
blocking native calls, prevent arbitrary allocations, or undo completed filesystem/OS
operations. Startup rollback restores selected registrations and shallow table state,
not all possible mutations of shared objects.

Use a private channel offered by the repository owner for sensitive vulnerability
reports, when available. Include affected version, platform, reproduction steps, and
impact. Do not put credentials, personal documents, or private paths in public issues.
No private reporting endpoint or response-time commitment is configured by this file.
