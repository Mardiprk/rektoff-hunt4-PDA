use anchor_lang::prelude::*;

declare_id!("9jDxrytrryLv31RNjccS8qAatqpYuzKVvXKTihCTBCEC");

#[program]
pub mod hunting {
    use super::*;

    pub fn initialize_profile(ctx: Context<InitializeProfile>, username: String) -> Result<()> {
        let profile = &mut ctx.accounts.user_profile;

        // FIX - 1
        // username can be DoS attack - cause it doen't check the max len of username
        require!(username.len() <= 32, MarketplaceError::UsernameTooLong);

        profile.authority = ctx.accounts.authority.key();
        profile.username = username;
        profile.nft_count = 0;
        profile.total_sales = 0;
        profile.is_active = true;
        profile.bump = ctx.bumps.user_profile;

        msg!("Profile initialized for user: {}", profile.username);

        Ok(())
    }

    pub fn update_profile_authority(ctx: Context<UpdateProfileAuthority>) -> Result<()> {
        let profile = &mut ctx.accounts.user_profile;

        msg!(
            "Updating profile authority from {} to {}",
            profile.authority,
            ctx.accounts.new_authority.key()
        );

        profile.authority = ctx.accounts.new_authority.key();
        msg!("Profile authority updated successfully");
        Ok(())
    }

    pub fn list_nft(ctx: Context<ListNft>, price: u64, nft_mint: Pubkey) -> Result<()> {
        let profile = &mut ctx.accounts.user_profile;

        // Check profile ownership
        require!(
            profile.authority == ctx.accounts.authority.key(),
            MarketplaceError::Unauthorized
        );

        // FIX - 2 
        // added .checked_add() instead of += operation, because it could've been easily been overflown, and
        // by adding the .checked_add() it'll throw an error instead of breaking the program
        profile.nft_count = profile.nft_count.checked_add(1).ok_or(MarketplaceError::Overflow)?;

        msg!("NFT {} listed for {} lamports", nft_mint, price);
        Ok(())
    }
}

// Account structures
#[account]
pub struct UserProfile {
    pub authority: Pubkey,
    pub username: String,
    pub nft_count: u64,
    pub total_sales: u64,
    pub is_active: bool,
    pub bump: u8,
}

// Context structures
#[derive(Accounts)]
#[instruction(username: String)]
pub struct InitializeProfile<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + 32 + (4 + 32) + 8 + 8 + 1 + 1,
        seeds = [b"profile", authority.key().as_ref(), username.as_ref()], // FIX - 4 
        bump
    )]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateProfileAuthority<'info> {
    #[account(mut, has_one = authority)]
    pub user_profile: Account<'info, UserProfile>,
    /// CHECK: New authority to set
    pub new_authority: UncheckedAccount<'info>,
    // FIX - 3
    // the authority should be a Signer, or else it could've been bypassed with a fake account
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct ListNft<'info> {
    #[account(mut)]
    pub user_profile: Account<'info, UserProfile>,
    pub authority: Signer<'info>,
}

#[error_code]
pub enum MarketplaceError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Username too long")]
    UsernameTooLong,
    #[msg("Overflow during arthmetic operation")]
    Overflow
}