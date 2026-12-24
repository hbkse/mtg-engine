use crate::helpers::*;
use crate::ids::INQUISITOR_EXARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Inquisitor Exarch: When this creature enters, choose one —
// • You gain 2 life.
// • Target opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INQUISITOR_EXARCH,
        "Inquisitor Exarch",
        "{W}{W}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::gain_life(2)),
                (
                    vec![TargetSpec::opponent()],
                    lose(2, PlayerRef::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• You gain 2 life.\n• Target opponent loses 2 life."),
    )
}
