use crate::helpers::*;
use crate::ids::DISCIPLE_OF_TEVESH_SZAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Disciple of Tevesh Szat: {T}: Target creature gets -1/-1 until end of turn.
// {4}{B}{B}, {T}, Sacrifice this creature: Target creature gets -6/-6 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_TEVESH_SZAT,
        "Disciple of Tevesh Szat",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{T}: Target creature gets -1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}{B}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -6, -6),
        )
        .with_text("{4}{B}{B}, {T}, Sacrifice this creature: Target creature gets -6/-6 until end of turn."),
    )
}
