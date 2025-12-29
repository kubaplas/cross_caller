use odra::prelude::*;

#[odra::module]
pub struct Depositer {
}

#[odra::module]
impl Depositer {
    #[odra(payable)]
    pub fn deposit(&self) {

    }
}

#[cfg(test)]
mod tests {
    use odra::casper_types::U512;
    use crate::depositer::Depositer;
    use odra::host::{Deployer, HostRef, NoArgs};
    use odra::prelude::Addressable;

    #[test]
    fn depositing() {
        let env = odra_test::env();
        let contract = Depositer::deploy(&env, NoArgs);

        let balance_before = env.balance_of(&contract.address());

        contract.with_tokens(U512::from(500_000_000_000u64)).deposit();

        let balance_after = env.balance_of(&contract.address());

        assert_eq!(balance_before + U512::from(500_000_000_000u64), balance_after);
    }
}
