use crate::helpers::*;
use crate::ids::AIRDROP_AERONAUTS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Airdrop Aeronauts: Flying
// Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AIRDROP_AERONAUTS,
        "Airdrop Aeronauts",
        "{3}{W}{W}",
        &["Dwarf", "Scout"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![],
            Effect::gain_life(5),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, you gain 5 life."),
    )
}
