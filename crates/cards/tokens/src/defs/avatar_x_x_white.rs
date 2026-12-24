use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::mana::Color;

/// A white Avatar creature token with "This creature's power and toughness
/// are each equal to your life total."
pub fn token() -> CardDefinition {
    creature("Avatar", &[Color::White], &["Avatar"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::LifeOf(PlayerRef::Controller),
                toughness: Amount::LifeOf(PlayerRef::Controller),
            },
        ))
}
