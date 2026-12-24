use crate::helpers::*;
use crate::ids::KOLAGHAN_FORERUNNERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kolaghan Forerunners: Trample
// Kolaghan Forerunners's power is equal to the number of creatures you control.
// Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLAGHAN_FORERUNNERS,
        "Kolaghan Forerunners",
        "{2}{R}",
        &["Human", "Berserker"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(3),
        },
    ))
    .dash("{2}{R}")
}
