use crate::helpers::*;
use crate::ids::AYSEN_CRUSADER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Aysen Crusader: Aysen Crusader's power and toughness are each equal to 2 plus the number of Soldiers and Warriors you control.
pub fn card() -> CardDefinition {
    let size = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Soldier")
                    .subtype("Warrior"),
            )),
            2,
        )
    };
    CardDefinition::creature(
        AYSEN_CRUSADER,
        "Aysen Crusader",
        "{2}{W}{W}",
        &["Human", "Knight"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: size(),
            toughness: size(),
        },
    ))
}
