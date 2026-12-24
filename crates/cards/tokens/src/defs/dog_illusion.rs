use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A blue Dog Illusion creature token with "This creature's power and
/// toughness are each equal to twice the number of cards in your hand."
pub fn token() -> CardDefinition {
    let twice_hand = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
            2,
        )
    };
    creature("Dog Illusion", &[Color::Blue], &["Dog", "Illusion"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: twice_hand(),
                toughness: twice_hand(),
            },
        ))
}
