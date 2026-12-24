use crate::helpers::{artifact_or_creature, count};
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A white Gnome Soldier artifact creature token with "This creature's
/// power and toughness are each equal to the number of artifacts and/or
/// creatures you control."
pub fn token() -> CardDefinition {
    let artifacts_and_creatures = || count(artifact_or_creature().you_control());
    creature(
        "Gnome Soldier",
        &[Color::White],
        &["Gnome", "Soldier"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_and_creatures(),
            toughness: artifacts_and_creatures(),
        },
    ))
}
