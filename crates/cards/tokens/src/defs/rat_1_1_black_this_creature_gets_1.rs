use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "This creature gets +1/+1 for each other Rat you control."
pub fn token() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::creature()
                .subtype("Rat")
                .you_control()
                .other(),
        )
    };
    creature("Rat", &[Color::Black], &["Rat"], 1, 1).with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: others(),
            toughness: others(),
        },
    ))
}
