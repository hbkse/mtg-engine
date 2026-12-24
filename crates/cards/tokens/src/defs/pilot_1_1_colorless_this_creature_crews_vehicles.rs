use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility, TapCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 colorless Pilot creature token with 'This creature crews
/// Vehicles as though its power were 2 greater.'" (rule 609.4; crew only,
/// not saddle).
pub fn token() -> CardDefinition {
    creature("Pilot", &[], &["Pilot"], 1, 1).with_ability(Ability::Static(
        StaticAbility::CountsForTapCosts {
            filter: ObjectFilter::attached_self(),
            costs: vec![TapCost::Crew],
            using_toughness: false,
            power_bonus: 2,
            power_times: 1,
        },
    ))
}
