use crate::ids::DEVOURING_SWARM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Devouring Swarm: Flying
// Sacrifice a creature: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURING_SWARM,
        "Devouring Swarm",
        "{1}{B}{B}",
        &["Insect"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Sacrifice a creature: This creature gets +1/+1 until end of turn."),
    )
}
