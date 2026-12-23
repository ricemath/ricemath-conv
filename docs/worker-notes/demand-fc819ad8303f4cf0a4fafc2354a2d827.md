Read the repository plan and provenance before changing the Python binding row.
Check the existing implementation and reproduce the reported refurb failure.
Keep changes within the Python, documentation and tool paths; preserve the core and C API.
Run focused binding checks and the offline project gate, recording concrete results.
The gate is running; refurb reproduced three style findings in existing importer tests. Transform adapters exist but their acceptance regression file is missing; add bounded executable checks.
