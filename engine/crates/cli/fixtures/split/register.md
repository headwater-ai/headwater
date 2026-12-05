# Pump requirements

This register keeps one requirement per row. `headwater split` turns each row into one requirement document.

| ID | Title | Summary | Requirement | Verification |
|---|---|---|---|---|
| HW-REQ-0001 | The pump starts on demand | The pump starts when a demand signal arrives. | The pump starts within 2 s of a demand signal. | Send a demand signal and time the start. |
| HW-REQ-0002 | The pump stops at low level | The pump stops before the sump runs dry. | The pump stops when the level falls below the low mark. | Lower the level and watch the pump stop. |
| PUMP-7 | The pump reports a fault | The pump tells the operator about a fault. | The pump raises an alarm when its motor overheats. | Heat the motor sensor and read the alarm. |
| HW-REQ-0004 | The pump runs \| or rests | The pump has two states. | The pump is either running or at rest. | Read the state register. |
| HW-REQ-0005 | The pump logs each start | Every start is recorded. | The pump writes one log line for each start. | Start the pump and read the log. |
