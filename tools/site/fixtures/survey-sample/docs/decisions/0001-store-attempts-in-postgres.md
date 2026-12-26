# Store attempts in Postgres

Status: superseded by [Deliver at least once](0002-deliver-at-least-once.md)

## Context

The queue must know which attempts it already made, so that it never sends a delivery twice.

## Decision

The queue keeps every delivery attempt in Postgres and checks that table before each send.

## Consequences

Each send costs one read. A delivery is never sent twice while the table is reachable.
