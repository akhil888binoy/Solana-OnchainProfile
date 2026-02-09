use anchor_lang::prelude::*;

declare_id!("9DSzJ6yt7XrGp9cETATaj3TEqfeD2iWP2f8aQaF6xEVw");

#[program]
pub mod onchainprofile {
    use super::*;

    pub fn initialize(ctx: Context<Initialize> , name : String , age:u64 , bio:String) -> Result<()> {
        ctx.accounts.new_account.authority = ctx.accounts.signer.key();
        ctx.accounts.new_account.name = name;
        ctx.accounts.new_account.age= age;
        ctx.accounts.new_account.bio = bio;
        msg!("Initialized Program: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn updatename(ctx: Context<ModifyProfile>  , name:String) ->  Result<()>{
        ctx.accounts.account.name = name;
        msg!("Updated Name: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn updateage(ctx: Context<ModifyProfile>  , age:u64) ->  Result<()>{
        ctx.accounts.account.age = age;
        msg!("Updated Age: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn updatebio(ctx: Context<ModifyProfile>  , bio:String) ->  Result<()>{
        ctx.accounts.account.bio = bio;
        msg!("Updated Bio: {:?}", ctx.program_id);
        Ok(())
    }


}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account( 
        init,
        payer = signer,
        seeds = [b"onchainprofile", signer.key().as_ref()],
        bump,
        space = 8 + 8 + 32
    )]
    pub new_account : Account<'info,Profile>,
    #[account(mut)]
    pub signer : Signer<'info>,
    pub system_program: Program<'info, System>
}


#[derive(Accounts)]
pub struct ModifyProfile <'info>{
    #[account(
        mut,
        has_one = authority,
        seeds = [b"onchainprofile", authority.key().as_ref()],
        bump
    )]
    pub account:Account<'info , Profile>,
    pub authority: Signer<'info>
}

#[account]
pub struct Profile{
    pub name: String,
    pub age:  u64,
    pub bio:  String,
    pub authority: Pubkey
}