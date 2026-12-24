use crate::helpers::*;
use crate::ids::FACEVAULTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Facevaulter: {B}, Sacrifice a Goblin: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FACEVAULTER,
        "Facevaulter",
        "{B}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin")),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{B}, Sacrifice a Goblin: This creature gets +2/+2 until end of turn."),
    )
}
