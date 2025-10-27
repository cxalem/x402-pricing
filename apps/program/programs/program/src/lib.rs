use anchor_lang::prelude::*;

declare_id!("4HkTopLWDig31hxPjBPyR5WGyUFpQMJjE87j915iHk4A");

#[program]
pub mod program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
