use crate::ids::THOUSAND_MOONS_INFANTRY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thousand Moons Infantry: Untap this creature during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUSAND_MOONS_INFANTRY,
        "Thousand Moons Infantry",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(Ability::Static(
        StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
