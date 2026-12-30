# Check catalogue

| Id | Name | Invariant | Needs |
|---|---|---|---|
| NC-ACC-001 | accounting conservation | starting balances + deposits - withdrawals == pool custody, in integer base units | deposit, withdraw |
| NC-DEP-001 | deposit behavior | a valid deposit raises custody by exactly the amount and changes the root | deposit, note-state |
| NC-WDR-001 | withdrawal behavior | a valid withdrawal pays exactly the amount and marks the note used | deposit, withdraw, note-state |
| NC-PRF-001 | rejected proof input | an invalid proof is rejected and leaves balances and pool state unchanged | deposit, withdraw, invalid-proof, note-state |
| NC-LIF-001 | note and root lifecycle | a used note stays used, double spends and unknown roots are rejected, rejection changes nothing | deposit, withdraw, note-state |
| NC-EVT-001 | public event schema | events publish exactly the documented public fields and no note secret material | deposit, withdraw, public-events |
| NC-TTL-001 | storage TTL lifetime | state needed for normal operation stays live for the documented storage lifetime | deposit, withdraw, note-state, ttl-advance, state-ttl |
| NC-RST-001 | archived state restoration | after archival and restoration, used notes stay used, known roots stay known and unspent notes can be withdrawn | deposit, withdraw, note-state, ttl-advance |
