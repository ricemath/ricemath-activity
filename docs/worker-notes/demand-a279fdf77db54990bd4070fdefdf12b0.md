I will update the crates.io release workflow to use the organisation token in the publish step.
I will first inspect the repository rules and the existing release-workflow checker.
I will add regression coverage for misplaced tokens and retain the existing release safeguards.
I will run the focused Node tests and the declared project gate without publishing or changing branches.
Located the OIDC assertions in gate-prerequisites.mjs; I will reuse that checker for positive and misplaced-token regression cases, preserving all other release checks.
