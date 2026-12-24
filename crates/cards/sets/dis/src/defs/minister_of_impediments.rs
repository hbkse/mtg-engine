use crate::ids::MINISTER_OF_IMPEDIMENTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Minister of Impediments: ({W/U} can be paid with either {W} or {U}.)
// {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINISTER_OF_IMPEDIMENTS,
        "Minister of Impediments",
        "{2}{W/U}",
        &["Human", "Advisor"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature."),
    )
}
