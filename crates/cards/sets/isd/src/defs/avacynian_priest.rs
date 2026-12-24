use crate::helpers::*;
use crate::ids::AVACYNIAN_PRIEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avacynian Priest: {1}, {T}: Tap target non-Human creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYNIAN_PRIEST,
        "Avacynian Priest",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Human"),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Tap target non-Human creature."),
    )
}
