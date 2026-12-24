use crate::ids::HOTSHOT_MECHANIC;
use mtg_engine_core::ability::{Ability, StaticAbility, TapCost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hotshot Mechanic: This creature crews Vehicles as though its power were 2 greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOTSHOT_MECHANIC,
        "Hotshot Mechanic",
        "{W}",
        &["Fox", "Pilot"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CountsForTapCosts {
        filter: ObjectFilter::attached_self(),
        costs: vec![TapCost::Crew],
        using_toughness: false,
        power_bonus: 2,
        power_times: 1,
    }))
}
