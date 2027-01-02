# Fixtures for the operations taxonomy

Eight pages that two public repositories wrote for their own operators: five alert pages and three procedures. Nobody wrote any of them for this entry. `engine/crates/cli/tests/operations_bundle.rs` types them on every run of the workspace suite.

## The source, the revision and the license

| Kind | Source | Revision | License |
|---|---|---|---|
| `playbook` | [prometheus-operator/runbooks](https://github.com/prometheus-operator/runbooks) | `a685d14cf5128bb30e2bf935c3983decd772d885`, of 2024-10-03 | Apache-2.0. The repository has no `NOTICE` file |
| `runbook` | [gitlab-com/runbooks](https://gitlab.com/gitlab-com/runbooks) | `3b4b0ef0b5b54cd6c36a8e8a279cd71e381967d4`, of 2026-12-29 | MIT, "Copyright (c) 2011-2026 GitLab, Inc." |

The first repository calls its pages runbooks. This entry types them as playbooks, and [the doctrine](../doctrine.md#the-two-words-and-which-source-this-entry-follows) says why. Each directory under `sources/` holds the license file of its repository.

## The pinned pages

The test reads this table. Each row names the kind, the pinned file, the path that the assembled document takes, and the SHA-256 of the pinned file. A digest that does not match fails the run, and so does a file under `sources/` with no row.

| Kind | Pinned source | Assembled path | SHA-256 of the pinned file |
|---|---|---|---|
| `playbook` | `sources/prometheus-operator/NodeRAIDDegraded.md` | `docs/playbooks/node-raid-degraded.md` | `f01020d0c8254046989b85bf90f24966418f89837d0b7c4adeaf7bdecbf1ac54` |
| `playbook` | `sources/prometheus-operator/NodeFilesystemSpaceFillingUp.md` | `docs/playbooks/node-filesystem-space-filling-up.md` | `4308c3a95316b047bf586fb6b4d58a9a40d2714d2de839e8bbddb13e2c8dc8c0` |
| `playbook` | `sources/prometheus-operator/etcdMembersDown.md` | `docs/playbooks/etcd-members-down.md` | `989a48c146f728ff49c231a6af87aa0618255994f6fbb89970e773089aa15f41` |
| `playbook` | `sources/prometheus-operator/KubeNodeNotReady.md` | `docs/playbooks/kube-node-not-ready.md` | `7f8347621b2dba5c38bcccd32e8fbd1fd7508bd99e278dee090535a3305df041` |
| `playbook` | `sources/prometheus-operator/NodeRAIDDiskFailure.md` | `docs/playbooks/node-raid-disk-failure.md` | `8b0e9df9e4ce8cbce25256868c2ff45c719461eaa99236204e8ed635ecaec400` |
| `runbook` | `sources/gitlab/walrecv-walg-upgrade.md` | `docs/runbooks/walrecv-walg-upgrade.md` | `7eb15bd065927766231ed0415bdd1cac738ca7626a7772689c0f34a2cbe354df` |
| `runbook` | `sources/gitlab/delete-projects-manually.md` | `docs/runbooks/delete-projects-manually.md` | `d33048970cdc7eb5c08c7c846cc039f454be03327912983a68a5b42a0d77f835` |
| `runbook` | `sources/gitlab/break-glass-ops-push.md` | `docs/runbooks/break-glass-ops-push.md` | `5b6516acb5de8d7793049258b54aee821b3eb9c4001b2f0615676a64bb88b447` |
