use crate::helpers::*;
use crate::ids::PARDIC_SWORDSMITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pardic Swordsmith: {R}, Discard a card at random: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARDIC_SWORDSMITH,
        "Pardic Swordsmith",
        "{2}{R}",
        &["Dwarf"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::DiscardAtRandom],
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("{R}, Discard a card at random: This creature gets +2/+0 until end of turn."),
    )
}
