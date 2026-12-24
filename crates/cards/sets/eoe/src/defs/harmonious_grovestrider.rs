use crate::helpers::*;
use crate::ids::HARMONIOUS_GROVESTRIDER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::target::ObjectFilter;

// Harmonious Grovestrider: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Harmonious Grovestrider's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || count(ObjectFilter::permanent().with_type(Land).you_control());
    CardDefinition::creature(
        HARMONIOUS_GROVESTRIDER,
        "Harmonious Grovestrider",
        "{3}{G}{G}",
        &["Beast"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
}
