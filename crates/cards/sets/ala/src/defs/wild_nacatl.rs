use crate::helpers::*;
use crate::ids::WILD_NACATL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Wild Nacatl: This creature gets +1/+1 as long as you control a Mountain.
// This creature gets +1/+1 as long as you control a Plains.
pub fn card() -> CardDefinition {
    let bonus = |land: &str| {
        Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().subtype(land), 1),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::creature(WILD_NACATL, "Wild Nacatl", "{G}", &["Cat", "Warrior"], 1, 1)
        .with_ability(bonus("Mountain"))
        .with_ability(bonus("Plains"))
}
