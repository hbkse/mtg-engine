use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A green Treefolk Warrior creature token with "This creature's power and
/// toughness are each equal to the number of Forests you control."
pub fn token() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    creature(
        "Treefolk Warrior",
        &[Color::Green],
        &["Treefolk", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: forests(),
            toughness: forests(),
        },
    ))
}
