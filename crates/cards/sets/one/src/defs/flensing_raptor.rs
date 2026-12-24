use crate::helpers::*;
use crate::ids::FLENSING_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Flensing Raptor: Flying
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature enters, another target creature you control with toxic gets +1/+1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLENSING_RAPTOR,
        "Flensing Raptor",
        "{2}{W}",
        &["Phyrexian", "Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                creatures_you_control().with_toxic().other(),
            )],
            pump_and_grant(0, 1, 1, Keyword::Flying),
        )
        .with_text("When this creature enters, another target creature you control with toxic gets +1/+1 and gains flying until end of turn."),
    )
}
