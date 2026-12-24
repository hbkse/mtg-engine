use crate::ids::MESA_LYNX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Mesa Lynx: During turns other than yours, this creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MESA_LYNX, "Mesa Lynx", "{1}{W}", &["Cat"], 2, 1).with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
