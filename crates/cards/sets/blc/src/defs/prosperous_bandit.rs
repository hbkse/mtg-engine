use crate::helpers::*;
use crate::ids::PROSPEROUS_BANDIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Prosperous Bandit: Offspring {1} (You may pay an additional {1} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// First strike
// Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPEROUS_BANDIT,
        "Prosperous Bandit",
        "{2}{R}",
        &["Raccoon", "Rogue"],
        2,
        2,
    )
    .offspring("{1}")
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("blb", token_ids::TREASURE),
                Amount::EventAmount,
            )
            .tokens_tapped(),
        )
        .with_text("Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens."),
    )
}
