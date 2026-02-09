use anchor_lang::prelude::*;

declare_id!("9DSzJ6yt7XrGp9cETATaj3TEqfeD2iWP2f8aQaF6xEVw");

#[program]
pub mod onchainprofile {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
