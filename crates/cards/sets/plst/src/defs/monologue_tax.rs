use crate::helpers::*;
use crate::ids::MONOLOGUE_TAX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Monologue Tax: Whenever an opponent casts their second spell each turn, you create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MONOLOGUE_TAX, "Monologue Tax", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 2),
            vec![],
            Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
        )
        .with_text(
            "Whenever an opponent casts their second spell each turn, you create a Treasure token.",
        ),
    )
}
