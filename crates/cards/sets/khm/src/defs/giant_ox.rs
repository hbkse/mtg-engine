use crate::ids::GIANT_OX;
use mtg_engine_core::ability::{Ability, StaticAbility, TapCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Giant Ox: This creature crews Vehicles using its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_OX, "Giant Ox", "{1}{W}", &["Ox"], 0, 6).with_ability(
        Ability::Static(StaticAbility::CountsForTapCosts {
            filter: ObjectFilter::attached_self(),
            costs: vec![TapCost::Crew],
            using_toughness: true,
            power_bonus: 0,
            power_times: 1,
        }),
    )
}
