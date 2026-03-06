use anchor_lang::prelude::*;

declare_id!("2gqz7VgUzLPAUt2EGZtZqZhqhSBPH4nHdVeYU5s7NaeV");

#[program]
pub mod nexxa_studios_film {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
