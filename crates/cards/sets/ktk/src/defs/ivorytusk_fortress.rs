use crate::helpers::*;
use crate::ids::IVORYTUSK_FORTRESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Ivorytusk Fortress: Untap each creature you control with a +1/+1 counter on it during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVORYTUSK_FORTRESS,
        "Ivorytusk Fortress",
        "{2}{W}{B}{G}",
        &["Elephant"],
        5,
        7,
    )
    .with_ability(Ability::Static(
        StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        },
    ))
}
