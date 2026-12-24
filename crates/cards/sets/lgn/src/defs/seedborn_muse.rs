use crate::ids::SEEDBORN_MUSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Seedborn Muse: Untap all permanents you control during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDBORN_MUSE,
        "Seedborn Muse",
        "{3}{G}{G}",
        &["Spirit"],
        2,
        4,
    )
    .with_ability(Ability::Static(
        StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: ObjectFilter::permanent().you_control(),
        },
    ))
}
