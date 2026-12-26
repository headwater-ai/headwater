# Runbook: replay the dead-letter queue

Use this runbook when deliveries are in the dead-letter queue after an outage at a customer's endpoint.

## Before you start

Confirm that the endpoint answers again. [The user guide](../guide/configure-webhooks.md#retries) says how the queue tries a failed delivery again.

## Steps

1. Count the deliveries in the dead-letter queue.
2. Replay them in batches of one hundred.
3. Watch the failure rate between batches, and stop if it rises.

## After

Record the replay in the incident notes.
