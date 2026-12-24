use crate::helpers::count;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// Beau: a legendary blue Ox creature token with "This creature's power and
/// toughness are each equal to the number of lands you control."
pub fn token() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    creature("Beau", &[Color::Blue], &["Ox"], 0, 0)
        .legendary()
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: lands(),
                toughness: lands(),
            },
        ))
}
