use crate::ids::ATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Atog: Sacrifice an artifact: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATOG, "Atog", "{1}{R}", &["Atog"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice an artifact: This creature gets +2/+2 until end of turn."),
    )
}
