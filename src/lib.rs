#![no_std]

use quasar_lang::prelude::*;

// Required by Quasar macro invariants to define the local program namespace.
declare_id!("11111111111111111111111111111111111111111111");

#[program]
mod quasar_poc {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn do_nothing(_ctx: Ctx<MyAccounts>) -> Result<(), ProgramError> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct MyAccounts<'info> {
    pub user: &'info Signer,
}
