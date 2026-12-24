use crate::helpers::card_types_in_your_graveyard;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;

/// A green Ooze creature token with "This creature's power is equal to the
/// number of card types among cards in your graveyard and its toughness is
/// equal to that number plus 1."
pub fn token() -> CardDefinition {
    creature("Ooze", &[Color::Green], &["Ooze"], 0, 1)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: card_types_in_your_graveyard(),
                toughness: Amount::Plus(Box::new(card_types_in_your_graveyard()), 1),
            },
        ))
}
