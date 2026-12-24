use crate::helpers::*;
use crate::ids::LOTHO_CORRUPT_SHIRRIFF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lotho, Corrupt Shirriff: Whenever a player casts their second spell each turn, you lose 1 life and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTHO_CORRUPT_SHIRRIFF,
        "Lotho, Corrupt Shirriff",
        "{W}{B}",
        &["Halfling", "Rogue"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("Whenever a player casts their second spell each turn, you lose 1 life and create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    )
}
