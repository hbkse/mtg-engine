use crate::ids::RAVENOUS_INTRUDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ravenous Intruder: Sacrifice an artifact: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_INTRUDER,
        "Ravenous Intruder",
        "{1}{R}",
        &["Gremlin"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice an artifact: This creature gets +2/+2 until end of turn."),
    )
}
