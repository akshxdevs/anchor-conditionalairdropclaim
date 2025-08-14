use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token::{self,Token,Transfer}};

declare_id!("ECTvprrKnihywEHfyPdCp3LwArKfyRyqzQXbcAweyEKk");

#[program]
pub mod anchor_airdropclaim {
    use anchor_spl::token::CloseAccount;

    use super::*;

    pub fn initialize(ctx: Context<Initialize>,age:u64,member:Option<bool>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow;
        escrow.mint = ctx.accounts.nft.key();
        escrow.bump = ctx.bumps.escrow;
        escrow.conditions.age = age;
        escrow.claimed_count = 0;
        escrow.mint = ctx.accounts.nft.key();
        escrow.owner = ctx.accounts.user.key();
        escrow.conditions.member = member.unwrap_or(false);
        escrow.conditions.claimed = false;
        escrow.conditions_satisfied = false;
        let now = Clock::get()?.unix_timestamp; 
        escrow.conditions.claim_time = now + 10;
        Ok(())
    }
        pub fn deposit_nft(ctx: Context<DepositNft>,amount:u64) -> Result<()> {
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_ata.to_account_info(),
            to: ctx.accounts.vault_ata.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        Ok(())
    }
    pub fn conditions_check(ctx: Context<Condition>)->Result<()> {
        let conditions = &mut ctx.accounts.escrow.conditions;
        let time = Clock::get()?.unix_timestamp;

        require!(!conditions.claimed,CustomError::AlreadyClaimed);
        require!(time < conditions.claim_time,CustomError::TimeoutForAirdrop);
        require!(conditions.age > 18,CustomError::UserAgeNotEligible);
        require!(conditions.member == true,CustomError::UserNotAMember);
        ctx.accounts.escrow.conditions_satisfied = true;
        Ok(())
    }
    pub fn claim(
        ctx: Context<Claim>,
    ) -> Result<()> {
        let receipt = &mut ctx.accounts.receipt;
        require!(!receipt.claimed, CustomError::AlreadyClaimed);
        receipt.claimed = true;
        receipt.recipient = ctx.accounts.recipient.key();
        receipt.escrow = ctx.accounts.escrow.key();
        receipt.bump = ctx.bumps.receipt;

        let escrow = &ctx.accounts.escrow;
        let seeds = &[b"escrow", escrow.mint.as_ref(), &[escrow.bump]];
        let signer = &[&seeds[..]];
        require!(escrow.conditions_satisfied == true,CustomError::UserNotEligible);
        let cpi_accounts = Transfer {
            from: ctx.accounts.vault_ata.to_account_info(),
            to: ctx.accounts.recipient_ata.to_account_info(),
            authority: ctx.accounts.escrow.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );
        token::transfer(cpi_ctx, 1_000_000_000)?;

        if ctx.accounts.vault_ata.lamports() == 0 {
            let cpi_accounts = CloseAccount {
                account: ctx.accounts.vault_ata.to_account_info(),
                destination: ctx.accounts.user.to_account_info(),
                authority: ctx.accounts.escrow.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_accounts,
                signer,
            );
            let _ = token::close_account(cpi_ctx);
        }

        let escrow_mut = &mut ctx.accounts.escrow;
        escrow_mut.claimed_count = escrow_mut.claimed_count.checked_add(1).unwrap();

        Ok(())
    }    
}

#[account]
pub struct Escrow{
    pub owner:Pubkey,
    pub conditions:Conditions,
    pub conditions_satisfied:bool,
    pub mint:Pubkey,
    pub bump:u8,
    pub claimed_count:u64
}impl Escrow {
    pub const SIZE:usize = 8 + 32 + 4 +10 + 32 + 1 + 8;
}

#[derive(AnchorDeserialize,AnchorSerialize,Clone, Copy,PartialEq,Eq)]
pub struct Conditions{
    pub age:u64,
    pub claimed:bool,
    pub claim_time:i64,
    pub member:bool,
}

#[account]
pub struct Vault{
    pub owner:Pubkey,
    pub bump:u8
}
#[account]
pub struct ClaimReceipt {
    pub escrow: Pubkey,
    pub recipient: Pubkey,
    pub bump: u8,
    pub claimed: bool,
}
impl ClaimReceipt {
    pub const SIZE: usize = 32 + 32 + 1 + 1;
}
#[derive(Accounts)]
pub struct Initialize <'info>{
    ///CHECKS nft account 
    #[account(mut)]
    pub nft:AccountInfo<'info>,
    #[account(
        init,
        seeds = [b"escrow",nft.key().as_ref()],
        payer = user,
        space =  8 + Escrow::SIZE,   
        bump,
    )]
    pub escrow:Account<'info,Escrow>,
    #[account(mut)]
    pub user:Signer<'info>,
    pub system_program: Program<'info,System>,
}

#[derive(Accounts)]
pub struct DepositNft<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    /// CHECKS nft account
    #[account(mut)]
    pub nft: AccountInfo<'info>,
    #[account(
        mut,
        seeds = [b"escrow", nft.key().as_ref()],
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
    /// CHECKS user token account
    #[account(mut)]
    pub user_ata: AccountInfo<'info>,
    /// CHECKS vault token account
    #[account(mut)]
    pub vault_ata: AccountInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,
    /// CHECK: NFT mint account
    pub nft: AccountInfo<'info>,
    #[account(
        mut,
        seeds = [b"escrow", nft.key().as_ref()],
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
    /// CHECK: vault oken account 
    #[account(mut)]
    pub vault_ata: AccountInfo<'info>,
    /// CHECK: user token account
    #[account(mut)]
    pub recipient_ata: AccountInfo<'info>,
    #[account(
        init,
        payer = recipient,
        seeds = [b"receipt", escrow.key().as_ref(), recipient.key().as_ref()],
        bump,
        space = 8 + ClaimReceipt::SIZE,
    )]
    pub receipt: Account<'info, ClaimReceipt>,

    #[account(mut)]
    pub user: SystemAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]

pub struct Condition<'info>{
    #[account(mut)]
    pub escrow:Account<'info,Escrow>,
    #[account(mut)]
    pub user:Signer<'info>,
    pub system_program:Program<'info,System>,
}

#[error_code]
pub enum CustomError {
    #[msg("Owner of the escrow not found/provided")]
    OwnerNotFound,
    #[msg("Already Claimed!")]
    AlreadyClaimed,
    #[msg("User not satisfied the following conditions!")]
    UserNotEligible,
    #[msg("Timeout to claim the airdrop, Better luck next time :)")]
    TimeoutForAirdrop,
    #[msg("User age is a minor not eligible!")]
    UserAgeNotEligible,
    #[msg("User is not a member!")]
    UserNotAMember,    
}