# Signing secrets

The queue signs each webhook with a secret that you hold, and sends the signature in a header.

## Check a signature

Compute the signature of the body with your secret, and compare it with the header. Drop a delivery when the two differ.

## Rotate a secret

Create a new secret in the dashboard. The queue signs with both secrets for one day, and then with the new one alone.
