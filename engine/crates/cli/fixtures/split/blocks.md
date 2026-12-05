# Pump requirements

Each requirement is one section at the second level.

## HW-REQ-0001 The pump starts on demand

The pump starts within 2 s of a demand signal.

### Note

A demand signal comes from the level switch.

## PUMP-2: The pump stops at low level

The pump stops when the level falls below the low mark.

```
## this line is inside a fence and opens no entry
```

## HW-REQ-0003 The pump reports a fault

The pump raises an alarm when its motor overheats.
