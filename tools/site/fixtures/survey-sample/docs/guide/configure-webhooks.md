# Configure webhooks

## Choose the events

Select the events that your endpoint receives. The queue sends nothing for an event that you did not select.

## Retries

The queue tries a failed delivery again with a longer wait each time. You can set the number of tries in the dashboard.

## Signatures

Each delivery is signed. [Signing secrets](signing-secrets.md) says how to check a signature and how to rotate a secret.
