I will update the release workflow to use the organisation registry secret only in the publish step.
I will retain the existing release checks and add a negative test for misplaced token configuration.
I will first demonstrate the revised check fails against the OIDC workflow, then run the focused checks and project gate offline.
Only the release workflow, its test files, and this required worker note will change.
The revised release test failed against the OIDC workflow as expected; the workflow now uses the organisation secret, and focused checks are next.
