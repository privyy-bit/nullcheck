use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(1_000);
    let to = a.new_funded_account(0);
    let note = a.make_note(2);
    must("deposit", a.deposit(&user, 1_000, &note))?;
    let root = a.current_root();
    let pool_before = a.pool_balance();

    let proof = a.valid_proof(&note, root, 1_000);
    must("withdraw", a.withdraw(&to, 1_000, &note, root, proof))?;

    eq("recipient balance", 1_000, a.balance_of(&to))?;
    eq("pool custody", pool_before - 1_000, a.pool_balance())?;
    if !a.is_spent(&note) {
        return Err(mismatch("note marked used", "note not marked used"));
    }
    last_event_matches(a, "withdraw")
}
