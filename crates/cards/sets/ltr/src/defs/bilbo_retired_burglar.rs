use crate::helpers::*;
use crate::ids::BILBO_RETIRED_BURGLAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bilbo, Retired Burglar: When Bilbo enters or leaves the battlefield, the Ring tempts you.
// Whenever Bilbo deals combat damage to a player, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_RETIRED_BURGLAR,
        "Bilbo, Retired Burglar",
        "{1}{U}{R}",
        &["Halfling", "Rogue"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![],
            Effect::ring_tempts_you(),
        )
        .with_text("When Bilbo enters or leaves the battlefield, the Ring tempts you."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
        )
        .with_text("Whenever Bilbo deals combat damage to a player, create a Treasure token."),
    )
}
