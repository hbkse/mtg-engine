use crate::helpers::*;
use crate::ids::RAVENOUS_CHUPACABRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ravenous Chupacabra: When this creature enters, destroy target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_CHUPACABRA,
        "Ravenous Chupacabra",
        "{2}{B}{B}",
        &["Beast", "Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls."),
    )
}
