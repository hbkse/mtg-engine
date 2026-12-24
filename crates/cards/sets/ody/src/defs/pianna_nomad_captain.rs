use crate::ids::PIANNA_NOMAD_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pianna, Nomad Captain: Whenever Pianna attacks, attacking creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIANNA_NOMAD_CAPTAIN,
        "Pianna, Nomad Captain",
        "{1}{W}{W}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().attacking()),
                1,
                1,
            ),
        )
        .with_text("Whenever Pianna attacks, attacking creatures get +1/+1 until end of turn."),
    )
}
