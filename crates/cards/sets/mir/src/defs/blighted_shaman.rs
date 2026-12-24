use crate::helpers::*;
use crate::ids::BLIGHTED_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blighted Shaman: {T}, Sacrifice a Swamp: Target creature gets +1/+1 until end of turn.
// {T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTED_SHAMAN,
        "Blighted Shaman",
        "{1}{B}",
        &["Human", "Cleric", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}, Sacrifice a Swamp: Target creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn."),
    )
}
