use crate::helpers::*;
use crate::ids::RELIC_ROBBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Relic Robber: Haste
// Whenever this creature deals combat damage to a player, that player creates a 0/1 colorless Goblin Construct artifact creature token with "This token can't block" and "At the beginning of your upkeep, this token deals 1 damage to you."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIC_ROBBER,
        "Relic Robber",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Triggering,
                token("znr", token_ids::GOBLIN_CONSTRUCT),
                Amount::Fixed(1),
            ),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player creates a 0/1 colorless Goblin Construct artifact creature token with \"This token can't block\" and \"At the beginning of your upkeep, this token deals 1 damage to you.\""),
    )
}
