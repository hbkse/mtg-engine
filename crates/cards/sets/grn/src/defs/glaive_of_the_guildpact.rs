use crate::helpers::*;
use crate::ids::GLAIVE_OF_THE_GUILDPACT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Menace, Vigilance},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Glaive of the Guildpact: Equipped creature gets +1/+0 for each Gate you control and has vigilance and menace. (A creature with menace can't be blocked except by two or more creatures.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        GLAIVE_OF_THE_GUILDPACT,
        "Glaive of the Guildpact",
        "{2}",
        "{3}",
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(ObjectFilter::permanent().you_control().subtype("Gate")),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
