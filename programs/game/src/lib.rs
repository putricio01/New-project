use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("3abFWCLDDyA2jHfnGLQUTX6W9jddXSMHt9jtyc6Xjfjc");

pub const GAME_SEED: &[u8] = b"game";
pub const VAULT_SEED: &[u8] = b"vault";

// These timeouts are intentionally conservative defaults.
pub const JOIN_TIMEOUT_SECONDS: i64 = 60 * 60; // 1 hour
pub const SETTLE_TIMEOUT_SECONDS: i64 = 60 * 60 * 24; // 24 hours

#[program]
pub mod game {
    use super::*;

    pub fn create_game(ctx: Context<CreateGame>, entry_amount: u64, match_id: u64) -> Result<()> {
        require!(entry_amount > 0, GameError::InvalidEntryAmount);
        require_server_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            ctx.accounts.authority.key(),
        )?;

        let clock = Clock::get()?;
        let game = &mut ctx.accounts.game;

        game.player1 = ctx.accounts.player1.key();
        game.player2 = Pubkey::default();
        game.entry_amount = entry_amount;
        game.authority = ctx.accounts.authority.key();
        game.match_id = match_id;
        game.state = GameState::Created;
        game.created_at = clock.unix_timestamp;
        game.joined_at = 0;
        game.bump = ctx.bumps.game;
        game.vault_bump = ctx.bumps.vault;

        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.player1.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        );
        transfer(cpi_ctx, entry_amount)?;

        Ok(())
    }

    pub fn join_game(ctx: Context<JoinGame>) -> Result<()> {
        let game = &mut ctx.accounts.game;
        require!(game.state == GameState::Created, GameError::GameNotCreated);
        require!(
            ctx.accounts.player2.key() != game.player1,
            GameError::SamePlayer
        );

        let clock = Clock::get()?;
        require!(
            clock.unix_timestamp <= game.created_at + JOIN_TIMEOUT_SECONDS,
            GameError::JoinWindowExpired
        );

        game.player2 = ctx.accounts.player2.key();
        game.state = GameState::Joined;
        game.joined_at = clock.unix_timestamp;

        let amount = game.entry_amount;
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.player2.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        );
        transfer(cpi_ctx, amount)?;

        Ok(())
    }

    pub fn settle_game(ctx: Context<SettleGame>, winner: Pubkey) -> Result<()> {
        require_server_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            ctx.accounts.authority.key(),
        )?;

        let game = &mut ctx.accounts.game;
        require!(game.state == GameState::Joined, GameError::GameNotJoined);
        require!(
            winner == game.player1 || winner == game.player2,
            GameError::InvalidWinner
        );
        require!(
            ctx.accounts.winner.key() == winner,
            GameError::WinnerAccountMismatch
        );

        let clock = Clock::get()?;
        require!(
            clock.unix_timestamp <= game.joined_at + SETTLE_TIMEOUT_SECONDS,
            GameError::SettleWindowExpired
        );

        let payout = game
            .entry_amount
            .checked_mul(2)
            .ok_or(GameError::MathOverflow)?;

        let game_key = game.key();
        let vault_seeds: &[&[u8]] = &[VAULT_SEED, game_key.as_ref(), &[game.vault_bump]];
        let signer = &[vault_seeds];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.winner.to_account_info(),
            },
            signer,
        );
        transfer(cpi_ctx, payout)?;

        game.state = GameState::Settled;

        Ok(())
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        let game = &mut ctx.accounts.game;
        let clock = Clock::get()?;

        match game.state {
            GameState::Created => {
                require!(
                    clock.unix_timestamp >= game.created_at + JOIN_TIMEOUT_SECONDS,
                    GameError::JoinStillOpen
                );
                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player1.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
            }
            GameState::Joined => {
                require!(
                    clock.unix_timestamp >= game.joined_at + SETTLE_TIMEOUT_SECONDS,
                    GameError::SettleStillOpen
                );
                require!(ctx.accounts.player2.is_signer, GameError::Player2MustSign);
                require!(
                    ctx.accounts.player2.key() == game.player2,
                    GameError::InvalidPlayer2
                );

                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player1.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player2.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
            }
            GameState::Settled => return err!(GameError::AlreadySettled),
            GameState::Refunded => return err!(GameError::AlreadyRefunded),
        }

        game.state = GameState::Refunded;

        Ok(())
    }

    pub fn force_refund(ctx: Context<ForceRefund>) -> Result<()> {
        require_server_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            ctx.accounts.authority.key(),
        )?;

        let game = &mut ctx.accounts.game;

        match game.state {
            GameState::Created => {
                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player1.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
            }
            GameState::Joined => {
                require!(
                    ctx.accounts.player2.key() == game.player2,
                    GameError::InvalidPlayer2
                );

                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player1.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
                transfer_from_vault(
                    &ctx.accounts.system_program,
                    &ctx.accounts.vault,
                    &ctx.accounts.player2.to_account_info(),
                    game,
                    game.entry_amount,
                )?;
            }
            GameState::Settled => return err!(GameError::AlreadySettled),
            GameState::Refunded => return err!(GameError::AlreadyRefunded),
        }

        game.state = GameState::Refunded;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(entry_amount: u64, match_id: u64)]
pub struct CreateGame<'info> {
    #[account(mut)]
    pub player1: Signer<'info>,
    /// CHECK: Stored in the game; does not need to sign on creation.
    pub authority: UncheckedAccount<'info>,
    #[account(address = crate::ID)]
    pub program: Program<'info, crate::program::Game>,
    #[account()]
    pub program_data: Account<'info, ProgramData>,
    #[account(
        init,
        payer = player1,
        space = 8 + Game::LEN,
        seeds = [GAME_SEED, player1.key().as_ref(), authority.key().as_ref(), &match_id.to_le_bytes()],
        bump
    )]
    pub game: Account<'info, Game>,
    #[account(
        init,
        payer = player1,
        space = 8 + Vault::LEN,
        seeds = [VAULT_SEED, game.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct JoinGame<'info> {
    #[account(mut)]
    pub player2: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, game.player1.as_ref(), game.authority.as_ref(), &game.match_id.to_le_bytes()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    #[account(
        mut,
        seeds = [VAULT_SEED, game.key().as_ref()],
        bump = game.vault_bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleGame<'info> {
    #[account(
        mut,
        has_one = authority,
        seeds = [GAME_SEED, game.player1.as_ref(), game.authority.as_ref(), &game.match_id.to_le_bytes()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    #[account(
        mut,
        seeds = [VAULT_SEED, game.key().as_ref()],
        bump = game.vault_bump
    )]
    pub vault: Account<'info, Vault>,
    /// CHECK: Winner pubkey is validated against game state in instruction logic.
    #[account(mut)]
    pub winner: UncheckedAccount<'info>,
    #[account(address = crate::ID)]
    pub program: Program<'info, crate::program::Game>,
    #[account()]
    pub program_data: Account<'info, ProgramData>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(
        mut,
        has_one = player1,
        seeds = [GAME_SEED, game.player1.as_ref(), game.authority.as_ref(), &game.match_id.to_le_bytes()],
        bump = game.bump,
        close = player1
    )]
    pub game: Account<'info, Game>,
    #[account(
        mut,
        seeds = [VAULT_SEED, game.key().as_ref()],
        bump = game.vault_bump,
        close = player1
    )]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub player1: Signer<'info>,
    /// CHECK: Required to sign for refunds after join.
    #[account(mut)]
    pub player2: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ForceRefund<'info> {
    #[account(
        mut,
        has_one = authority,
        has_one = player1,
        seeds = [GAME_SEED, game.player1.as_ref(), game.authority.as_ref(), &game.match_id.to_le_bytes()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    #[account(
        mut,
        seeds = [VAULT_SEED, game.key().as_ref()],
        bump = game.vault_bump
    )]
    pub vault: Account<'info, Vault>,
    /// CHECK: Validated by `has_one = player1`; receives refund.
    #[account(mut)]
    pub player1: UncheckedAccount<'info>,
    /// CHECK: Validated in instruction logic for joined games; receives refund.
    #[account(mut)]
    pub player2: UncheckedAccount<'info>,
    #[account(address = crate::ID)]
    pub program: Program<'info, crate::program::Game>,
    #[account()]
    pub program_data: Account<'info, ProgramData>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Game {
    pub player1: Pubkey,
    pub player2: Pubkey,
    pub entry_amount: u64,
    pub authority: Pubkey,
    pub match_id: u64,
    pub state: GameState,
    pub created_at: i64,
    pub joined_at: i64,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Game {
    pub const LEN: usize = 32 + 32 + 8 + 32 + 8 + 1 + 8 + 8 + 1 + 1;
}

#[account]
pub struct Vault {}

impl Vault {
    pub const LEN: usize = 0;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GameState {
    Created = 0,
    Joined = 1,
    Settled = 2,
    Refunded = 3,
}

#[error_code]
pub enum GameError {
    #[msg("Entry amount must be greater than zero.")]
    InvalidEntryAmount,
    #[msg("Missing bump for PDA.")]
    MissingBump,
    #[msg("Provided programdata account does not belong to this program.")]
    InvalidProgramData,
    #[msg("Program has no upgrade authority configured.")]
    ProgramNotUpgradeable,
    #[msg("Authority must match the trusted server authority.")]
    InvalidServerAuthority,
    #[msg("Game is not in created state.")]
    GameNotCreated,
    #[msg("Game is not in joined state.")]
    GameNotJoined,
    #[msg("Player2 cannot be the same as player1.")]
    SamePlayer,
    #[msg("Join window has expired.")]
    JoinWindowExpired,
    #[msg("Join timeout has not elapsed yet.")]
    JoinStillOpen,
    #[msg("Settle window has expired.")]
    SettleWindowExpired,
    #[msg("Settle timeout has not elapsed yet.")]
    SettleStillOpen,
    #[msg("Winner must be player1 or player2.")]
    InvalidWinner,
    #[msg("Winner account does not match winner pubkey.")]
    WinnerAccountMismatch,
    #[msg("Player2 must sign for refunds after join.")]
    Player2MustSign,
    #[msg("Player2 does not match game record.")]
    InvalidPlayer2,
    #[msg("Game already settled.")]
    AlreadySettled,
    #[msg("Game already refunded.")]
    AlreadyRefunded,
    #[msg("Arithmetic overflow.")]
    MathOverflow,
}

fn transfer_from_vault<'info>(
    system_program: &Program<'info, System>,
    vault: &Account<'info, Vault>,
    to: &AccountInfo<'info>,
    game: &Account<'info, Game>,
    amount: u64,
) -> Result<()> {
    let game_key = game.key();
    let vault_seeds: &[&[u8]] = &[VAULT_SEED, game_key.as_ref(), &[game.vault_bump]];
    let signer = &[vault_seeds];

    let cpi_ctx = CpiContext::new_with_signer(
        system_program.to_account_info(),
        Transfer {
            from: vault.to_account_info(),
            to: to.clone(),
        },
        signer,
    );
    transfer(cpi_ctx, amount)
}

fn require_server_authority<'info>(
    program: &Program<'info, crate::program::Game>,
    program_data: &Account<'info, ProgramData>,
    authority: Pubkey,
) -> Result<()> {
    require!(
        program.programdata_address()? == Some(program_data.key()),
        GameError::InvalidProgramData
    );

    let upgrade_authority = program_data
        .upgrade_authority_address
        .ok_or(GameError::ProgramNotUpgradeable)?;

    require_keys_eq!(
        authority,
        upgrade_authority,
        GameError::InvalidServerAuthority
    );

    Ok(())
}
