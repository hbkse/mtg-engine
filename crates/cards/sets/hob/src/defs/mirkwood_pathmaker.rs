use crate::helpers::*;
use crate::ids::MIRKWOOD_PATHMAKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Mirkwood Pathmaker: Mirkwood Pathmaker's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || count(ObjectFilter::permanent().with_type(Land).you_control());
    CardDefinition::creature(
        MIRKWOOD_PATHMAKER,
        "Mirkwood Pathmaker",
        "{2}{G}",
        &["Elf", "Ranger"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
}
