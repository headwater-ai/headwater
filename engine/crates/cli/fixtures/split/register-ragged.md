# Pump requirements

| ID | Title | Summary | Requirement | Verification |
|---|---|---|---|---|
| HW-REQ-0001 | The pump starts on demand | The pump starts when a demand signal arrives. | The pump starts within 2 s of a demand signal. | Send a demand signal and time the start. |
| HW-REQ-0002 | The pump stops at low level | The pump stops before the sump runs dry. | The pump stops when the level falls below the low mark. |
| HW-REQ-0003 | The pump reports a fault | The pump tells the operator about a fault. | The pump raises an alarm when its motor overheats. | Heat the motor sensor and read the alarm. |
