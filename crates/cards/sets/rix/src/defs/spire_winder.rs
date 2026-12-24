use crate::ids::SPIRE_WINDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Spire Winder: Flying
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// This creature gets +1/+1 as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_WINDER, "Spire Winder", "{3}{U}", &["Snake"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ascend())
        .with_ability(Ability::as_long_as(
            Condition::citys_blessing(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
}
