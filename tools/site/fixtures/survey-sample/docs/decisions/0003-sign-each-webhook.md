# Sign each webhook

Status: accepted

## Context

A customer's endpoint cannot tell a real delivery from a forged one.

## Decision

The queue signs each webhook with a secret that the customer holds, and sends the signature in a header.

## Consequences

Customers verify the signature before they act on a delivery. A secret must be rotated when it leaks.
