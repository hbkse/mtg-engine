use crate::ids::INTREPID_HERO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intrepid Hero: {T}: Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_HERO,
        "Intrepid Hero",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature with power 4 or greater."),
    )
}
