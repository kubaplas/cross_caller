use crate::depositer::DepositerContractRef;
use odra::prelude::*;
use odra::ContractRef;

#[odra::module]
pub struct CrossCaller {
    pub depositer: External<DepositerContractRef>
}

#[odra::module]
impl CrossCaller {
    pub fn init(&mut self, depositer_address: Address) {
        self.depositer.set(depositer_address);
    }

    #[odra(payable)]
    pub fn deposit_through(&self) {
        let amount = self.env().attached_value();
        self.depositer.with_tokens(amount).deposit();
    }
}

#[cfg(test)]
mod tests {
    use crate::crosscaller::{CrossCaller, CrossCallerInitArgs};
    use crate::depositer::Depositer;
    use odra::casper_types::U512;
    use odra::host::{Deployer, HostRef, NoArgs};
    use odra::prelude::Addressable;

    #[test]
    fn cross_calling() {
        let env = odra_test::env();
        let depositer = Depositer::deploy(&env, NoArgs);
        let cross_caller = CrossCaller::deploy(&env, CrossCallerInitArgs {
            depositer_address: depositer.address(),
        });

        let balance_before = env.balance_of(&cross_caller.address());

        cross_caller.with_tokens(U512::from(500_000_000_000u64)).deposit_through();

        let balance_after = env.balance_of(&depositer.address());

        assert_eq!(balance_before + U512::from(500_000_000_000u64), balance_after);
    }
}
