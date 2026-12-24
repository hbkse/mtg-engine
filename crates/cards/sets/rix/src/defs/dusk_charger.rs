use crate::ids::DUSK_CHARGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Dusk Charger: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// This creature gets +2/+2 as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSK_CHARGER, "Dusk Charger", "{3}{B}", &["Horse"], 3, 3)
        .with_ability(Ability::ascend())
        .with_ability(Ability::as_long_as(
            Condition::citys_blessing(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}
