use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::mana::Color;

/// A white and black Spirit enchantment creature token with "This creature's
/// power and toughness are each equal to the number of experience counters
/// you have."
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::White, Color::Black], &["Spirit"], 0, 0)
        .also_type(CardType::Enchantment)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::experience(PlayerRef::Controller),
                toughness: Amount::experience(PlayerRef::Controller),
            },
        ))
}
