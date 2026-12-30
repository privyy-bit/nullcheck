use super::*;

/// Amounts in base units, including the 1-unit boundary and a large value.
const DEPOSITS: [i128; 4] = [1, 7, 1_000_000_000_000, 12_345_678_901];

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let funded: i128 = DEPOSITS.iter().sum::<i128>() + 5;
    let user = a.new_funded_account(funded);
    let recipient = a.new_funded_account(0);
    let start_user = a.balance_of(&user);
    let start_pool = a.pool_balance();
    let start_recipient = a.balance_of(&recipient);

    let mut notes = Vec::new();
    let mut expected_pool = start_pool;
    for (i, amt) in DEPOSITS.iter().enumerate() {
        let n = a.make_note(100 + i as u32);
        must("deposit", a.deposit(&user, *amt, &n))?;
        expected_pool += amt;
        eq(
            "pool custody after deposit",
            expected_pool,
            a.pool_balance(),
        )?;
        notes.push(n);
    }
    eq(
        "user balance",
        start_user - DEPOSITS.iter().sum::<i128>(),
        a.balance_of(&user),
    )?;

    // Withdraw the boundary 1-unit note and the largest note.
    let root = a.current_root();
    let mut withdrawn = 0i128;
    for idx in [0usize, 2] {
        let amt = DEPOSITS[idx];
        let proof = a.valid_proof(&notes[idx], root, amt);
        must(
            "withdraw",
            a.withdraw(&recipient, amt, &notes[idx], root, proof),
        )?;
        withdrawn += amt;
        expected_pool -= amt;
        eq(
            "pool custody after withdraw",
            expected_pool,
            a.pool_balance(),
        )?;
    }
    eq(
        "recipient balance",
        start_recipient + withdrawn,
        a.balance_of(&recipient),
    )?;

    // Conservation, summed independently of the pool's own counters.
    let total = a.balance_of(&user) + a.balance_of(&recipient) + a.pool_balance();
    eq(
        "sum of all balances",
        start_user + start_pool + start_recipient,
        total,
    )?;
    eq(
        "pool custody",
        start_pool + DEPOSITS.iter().sum::<i128>() - withdrawn,
        a.pool_balance(),
    )
}
