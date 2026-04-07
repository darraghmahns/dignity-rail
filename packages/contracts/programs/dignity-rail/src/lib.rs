use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkgMQhgWwq6R");

#[program]
pub mod dignity_rail {
    use super::*;

    pub fn create_campaign(
        ctx: Context<CreateCampaign>,
        params: CreateCampaignParams,
    ) -> Result<()> {
        let campaign = &mut ctx.accounts.campaign;
        campaign.bump = ctx.bumps.campaign;
        campaign.authority = ctx.accounts.authority.key();
        campaign.settlement_mint = ctx.accounts.settlement_mint.key();
        campaign.treasury_vault = ctx.accounts.treasury_vault.key();
        campaign.name = params.name;
        campaign.campaign_code = params.campaign_code;
        campaign.status = CampaignStatus::Draft;
        campaign.redemption_policy = params.redemption_policy;
        campaign.entitlement_count = 0;
        campaign.redemption_count = 0;

        emit!(CampaignCreated {
            campaign: campaign.key(),
            authority: campaign.authority,
            settlement_mint: campaign.settlement_mint,
        });

        Ok(())
    }

    pub fn fund_campaign(ctx: Context<FundCampaign>, amount: u64) -> Result<()> {
        require!(amount > 0, DignityRailError::InvalidAmount);

        token::transfer(ctx.accounts.into_transfer_context(), amount)?;

        let campaign = &mut ctx.accounts.campaign;
        campaign.status = CampaignStatus::Funded;

        Ok(())
    }

    pub fn approve_merchant(
        ctx: Context<ApproveMerchant>,
        payout_destination: Pubkey,
        label: String,
    ) -> Result<()> {
        require!(!label.is_empty(), DignityRailError::InvalidMerchantLabel);

        let merchant = &mut ctx.accounts.merchant;
        merchant.bump = ctx.bumps.merchant;
        merchant.campaign = ctx.accounts.campaign.key();
        merchant.authority = ctx.accounts.merchant_authority.key();
        merchant.payout_destination = payout_destination;
        merchant.label = label;
        merchant.status = MerchantStatus::Approved;

        emit!(MerchantApproved {
            campaign: merchant.campaign,
            merchant: merchant.key(),
            merchant_authority: merchant.authority,
        });

        Ok(())
    }

    pub fn freeze_merchant(ctx: Context<FreezeMerchant>) -> Result<()> {
        ctx.accounts.merchant.status = MerchantStatus::Frozen;
        Ok(())
    }

    pub fn register_entitlement_root(
        ctx: Context<RegisterEntitlementRoot>,
        root: [u8; 32],
        expiry_ts: i64,
    ) -> Result<()> {
        let entitlement_root = &mut ctx.accounts.entitlement_root;
        entitlement_root.bump = ctx.bumps.entitlement_root;
        entitlement_root.campaign = ctx.accounts.campaign.key();
        entitlement_root.root = root;
        entitlement_root.expiry_ts = expiry_ts;

        ctx.accounts.campaign.entitlement_count = ctx
            .accounts
            .campaign
            .entitlement_count
            .checked_add(1)
            .ok_or(DignityRailError::MathOverflow)?;

        emit!(EntitlementRootRegistered {
            campaign: ctx.accounts.campaign.key(),
            entitlement_root: entitlement_root.key(),
            expiry_ts,
        });

        Ok(())
    }

    pub fn redeem_entitlement(
        ctx: Context<RedeemEntitlement>,
        entitlement_hash: [u8; 32],
        amount: u64,
    ) -> Result<()> {
        require!(amount > 0, DignityRailError::InvalidAmount);
        require!(
            ctx.accounts.merchant.status == MerchantStatus::Approved,
            DignityRailError::MerchantNotApproved
        );

        let campaign = &mut ctx.accounts.campaign;
        let redemption = &mut ctx.accounts.redemption;
        redemption.bump = ctx.bumps.redemption;
        redemption.campaign = campaign.key();
        redemption.merchant = ctx.accounts.merchant.key();
        redemption.entitlement_hash = entitlement_hash;
        redemption.amount = amount;
        redemption.redeemed_at = Clock::get()?.unix_timestamp;

        let signer_seeds: &[&[u8]] = &[
            b"campaign",
            campaign.campaign_code.as_bytes(),
            &[campaign.bump],
        ];

        token::transfer(
            ctx.accounts
                .into_settlement_context()
                .with_signer(&[signer_seeds]),
            amount,
        )?;

        campaign.redemption_count = campaign
            .redemption_count
            .checked_add(1)
            .ok_or(DignityRailError::MathOverflow)?;
        campaign.status = CampaignStatus::Active;

        emit!(EntitlementRedeemed {
            campaign: campaign.key(),
            merchant: ctx.accounts.merchant.key(),
            redemption: redemption.key(),
            amount,
        });

        Ok(())
    }

    pub fn refund_expired_balance(_ctx: Context<RefundExpiredBalance>, amount: u64) -> Result<()> {
        require!(amount > 0, DignityRailError::InvalidAmount);
        Ok(())
    }

    pub fn close_campaign(ctx: Context<CloseCampaign>) -> Result<()> {
        ctx.accounts.campaign.status = CampaignStatus::Closed;
        Ok(())
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CreateCampaignParams {
    pub name: String,
    pub campaign_code: String,
    pub redemption_policy: RedemptionPolicy,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum CampaignStatus {
    Draft,
    Funded,
    Active,
    Paused,
    Closed,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum RedemptionPolicy {
    Cash,
    Restricted,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum MerchantStatus {
    Pending,
    Approved,
    Frozen,
}

#[account]
pub struct Campaign {
    pub bump: u8,
    pub authority: Pubkey,
    pub settlement_mint: Pubkey,
    pub treasury_vault: Pubkey,
    pub name: String,
    pub campaign_code: String,
    pub status: CampaignStatus,
    pub redemption_policy: RedemptionPolicy,
    pub entitlement_count: u64,
    pub redemption_count: u64,
}

impl Campaign {
    pub const MAX_NAME_LEN: usize = 120;
    pub const MAX_CODE_LEN: usize = 64;
    pub const LEN: usize =
        8 + 1 + 32 + 32 + 32 + 4 + Self::MAX_NAME_LEN + 4 + Self::MAX_CODE_LEN + 1 + 1 + 8 + 8;
}

#[account]
pub struct Merchant {
    pub bump: u8,
    pub campaign: Pubkey,
    pub authority: Pubkey,
    pub payout_destination: Pubkey,
    pub label: String,
    pub status: MerchantStatus,
}

impl Merchant {
    pub const MAX_LABEL_LEN: usize = 120;
    pub const LEN: usize = 8 + 1 + 32 + 32 + 32 + 4 + Self::MAX_LABEL_LEN + 1;
}

#[account]
pub struct EntitlementRoot {
    pub bump: u8,
    pub campaign: Pubkey,
    pub root: [u8; 32],
    pub expiry_ts: i64,
}

impl EntitlementRoot {
    pub const LEN: usize = 8 + 1 + 32 + 32 + 8;
}

#[account]
pub struct Redemption {
    pub bump: u8,
    pub campaign: Pubkey,
    pub merchant: Pubkey,
    pub entitlement_hash: [u8; 32],
    pub amount: u64,
    pub redeemed_at: i64,
}

impl Redemption {
    pub const LEN: usize = 8 + 1 + 32 + 32 + 32 + 8 + 8;
}

#[derive(Accounts)]
#[instruction(params: CreateCampaignParams)]
pub struct CreateCampaign<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub settlement_mint: Account<'info, Mint>,
    #[account(
        init,
        payer = authority,
        space = Campaign::LEN,
        seeds = [b"campaign", params.campaign_code.as_bytes()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        init,
        payer = authority,
        token::mint = settlement_mint,
        token::authority = campaign
    )]
    pub treasury_vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct FundCampaign<'info> {
    #[account(mut, has_one = settlement_mint)]
    pub campaign: Account<'info, Campaign>,
    pub settlement_mint: Account<'info, Mint>,
    #[account(mut)]
    pub contributor: Signer<'info>,
    #[account(mut)]
    pub contributor_token_account: Account<'info, TokenAccount>,
    #[account(mut, address = campaign.treasury_vault)]
    pub treasury_vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

impl<'info> FundCampaign<'info> {
    pub fn into_transfer_context(&self) -> CpiContext<'_, '_, '_, 'info, Transfer<'info>> {
        CpiContext::new(
            self.token_program.to_account_info(),
            Transfer {
                from: self.contributor_token_account.to_account_info(),
                to: self.treasury_vault.to_account_info(),
                authority: self.contributor.to_account_info(),
            },
        )
    }
}

#[derive(Accounts)]
#[instruction(_payout_destination: Pubkey, _label: String)]
pub struct ApproveMerchant<'info> {
    #[account(mut, has_one = authority)]
    pub campaign: Account<'info, Campaign>,
    pub authority: Signer<'info>,
    pub merchant_authority: UncheckedAccount<'info>,
    #[account(
        init,
        payer = authority,
        space = Merchant::LEN,
        seeds = [b"merchant", campaign.key().as_ref(), merchant_authority.key().as_ref()],
        bump
    )]
    pub merchant: Account<'info, Merchant>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FreezeMerchant<'info> {
    #[account(has_one = authority)]
    pub campaign: Account<'info, Campaign>,
    pub authority: Signer<'info>,
    #[account(mut, has_one = campaign)]
    pub merchant: Account<'info, Merchant>,
}

#[derive(Accounts)]
#[instruction(_root: [u8; 32], _expiry_ts: i64)]
pub struct RegisterEntitlementRoot<'info> {
    #[account(mut, has_one = authority)]
    pub campaign: Account<'info, Campaign>,
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = EntitlementRoot::LEN,
        seeds = [b"entitlement_root", campaign.key().as_ref(), &_root],
        bump
    )]
    pub entitlement_root: Account<'info, EntitlementRoot>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(entitlement_hash: [u8; 32], _amount: u64)]
pub struct RedeemEntitlement<'info> {
    #[account(mut)]
    pub campaign: Account<'info, Campaign>,
    #[account(mut, has_one = campaign)]
    pub merchant: Account<'info, Merchant>,
    #[account(mut, address = campaign.treasury_vault)]
    pub treasury_vault: Account<'info, TokenAccount>,
    #[account(mut, address = merchant.payout_destination)]
    pub merchant_token_account: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = payer,
        space = Redemption::LEN,
        seeds = [b"redemption", campaign.key().as_ref(), &entitlement_hash],
        bump
    )]
    pub redemption: Account<'info, Redemption>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

impl<'info> RedeemEntitlement<'info> {
    pub fn into_settlement_context(&self) -> CpiContext<'_, '_, '_, 'info, Transfer<'info>> {
        CpiContext::new(
            self.token_program.to_account_info(),
            Transfer {
                from: self.treasury_vault.to_account_info(),
                to: self.merchant_token_account.to_account_info(),
                authority: self.campaign.to_account_info(),
            },
        )
    }
}

#[derive(Accounts)]
pub struct RefundExpiredBalance<'info> {
    #[account(mut, has_one = authority)]
    pub campaign: Account<'info, Campaign>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CloseCampaign<'info> {
    #[account(mut, has_one = authority)]
    pub campaign: Account<'info, Campaign>,
    pub authority: Signer<'info>,
}

#[event]
pub struct CampaignCreated {
    pub campaign: Pubkey,
    pub authority: Pubkey,
    pub settlement_mint: Pubkey,
}

#[event]
pub struct MerchantApproved {
    pub campaign: Pubkey,
    pub merchant: Pubkey,
    pub merchant_authority: Pubkey,
}

#[event]
pub struct EntitlementRootRegistered {
    pub campaign: Pubkey,
    pub entitlement_root: Pubkey,
    pub expiry_ts: i64,
}

#[event]
pub struct EntitlementRedeemed {
    pub campaign: Pubkey,
    pub merchant: Pubkey,
    pub redemption: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum DignityRailError {
    #[msg("Amount must be greater than zero.")]
    InvalidAmount,
    #[msg("Merchant must have a non-empty label.")]
    InvalidMerchantLabel,
    #[msg("Merchant is not approved for redemption.")]
    MerchantNotApproved,
    #[msg("Math overflow.")]
    MathOverflow,
}
