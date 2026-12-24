use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A white Spirit Cleric creature token with "This creature's power and
/// toughness are each equal to the number of Spirits you control."
pub fn token() -> CardDefinition {
    let spirits = || count(ObjectFilter::permanent().subtype("Spirit").you_control());
    creature(
        "Spirit Cleric",
        &[Color::White],
        &["Spirit", "Cleric"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: spirits(),
            toughness: spirits(),
        },
    ))
}
