//! Reusable card components shared by the Familion Dashboard (`Screen::Dashboard`)
//! and companion analytics/overview views.

pub mod balance_hero_card;
pub mod category_spending_card;
pub mod goals_progress_card;
pub mod home_commitments;
pub mod home_hero;
pub mod loans_plans_overview_card;
pub mod recent_transactions_card;
pub mod scope_network_card;
pub mod surface;
pub mod wallet_strip;
pub mod weekly_cashflow_card;

pub use balance_hero_card::{BalanceHeroCard, BalanceHeroData, BalanceHeroHoldActions};
pub use category_spending_card::{CategorySpendingCard, CategorySpendingItem};
pub use goals_progress_card::{
    GoalProgressItem, GoalTarget, GoalsFooterAction, GoalsHeaderAction, GoalsProgressCard,
};
pub use home_commitments::HomeCommitments;
pub use home_hero::HomeHero;
pub use loans_plans_overview_card::{LoansOverviewBox, LoansPlansOverviewCard};
pub use recent_transactions_card::{
    RecentTransactionsCard, RecentTxFooterAction, RecentTxItem, RecentTxMode, render_tx_item,
};
pub use scope_network_card::{
    FamilyNetworkItem, JoinRequestNetworkItem, MemberNetworkItem, PendingInviteItem,
    ScopeNetworkCard, ScopeNetworkData, short_role_label,
};
pub use surface::{DashboardSurface, render_capsule_bar, render_icon_well};
pub use wallet_strip::{WalletStrip, WalletStripItem, WalletStripVariant};
pub use weekly_cashflow_card::{WeeklyCashflowBar, WeeklyCashflowCard};
