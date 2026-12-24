use crate::helpers::*;
use crate::ids::BURROWGUARD_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Burrowguard Mentor: Trample
// Burrowguard Mentor's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURROWGUARD_MENTOR,
        "Burrowguard Mentor",
        "{G}{W}",
        &["Rabbit", "Soldier"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
}
