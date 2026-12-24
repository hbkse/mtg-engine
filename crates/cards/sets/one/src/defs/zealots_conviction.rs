use crate::helpers::*;
use crate::ids::ZEALOTS_CONVICTION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Zealot's Conviction: Flash
// Enchant creature
// Enchanted creature gets +1/+1.
// Corrupted — As long as an opponent has three or more poison counters, enchanted creature gets an additional +1/+0 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ZEALOTS_CONVICTION,
        "Zealot's Conviction",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(self_static(
        corrupted(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        corrupted(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
