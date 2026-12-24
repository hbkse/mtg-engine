use crate::helpers::*;
use crate::ids::STERLING_KEYKEEPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sterling Keykeeper: {2}, {T}: Tap target non-Mount creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERLING_KEYKEEPER,
        "Sterling Keykeeper",
        "{1}{W}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Mount"),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Tap target non-Mount creature."),
    )
}
