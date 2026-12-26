# Deliver at least once

Status: accepted

## Context

The check before each send made the table a single point of failure for every delivery.

## Decision

Retrying a delivery is safe, so the queue may send one attempt twice. Each delivery carries an idempotency key, and the customer's endpoint drops a repeat.

## Consequences

A worker sends without a read. Customers must honor the idempotency key.
