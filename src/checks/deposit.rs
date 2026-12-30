use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(1_000);
    let note = a.make_note(1);
    let before_root = a.current_root();
    let before_pool = a.pool_balance();

    must("deposit", a.deposit(&user, 400, &note))?;

    eq("pool custody", before_pool + 400, a.pool_balance())?;
    eq("user balance", 600, a.balance_of(&user))?;
    if a.current_root() == before_root {
        return Err(mismatch("root changes after a deposit", "root unchanged"));
    }
    if !a.is_known_root(a.current_root()) {
        return Err(mismatch("new root is a known root", "new root unknown"));
    }
    if a.is_spent(&note) {
        return Err(mismatch("fresh note is unspent", "note marked spent"));
    }
    last_event_matches(a, "deposit")
}
