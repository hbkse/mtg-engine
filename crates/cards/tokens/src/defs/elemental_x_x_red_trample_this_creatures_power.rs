use crate::helpers::{count, instant_or_sorcery_in_your_graveyard};
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Trample, KeywordAbility, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

/// A red Elemental creature token with trample and "This creature's power and
/// toughness are each equal to the number of instant and sorcery cards in your
/// graveyard plus the number of cards with flashback you own in exile."
pub fn token() -> CardDefinition {
    let size = || {
        count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                instant_or_sorcery_in_your_graveyard(),
                ObjectFilter::card_in_exile()
                    .you_own()
                    .with_keyword_ability(KeywordAbility::Flashback, true),
            ]))
    };
    creature("Elemental", &[Color::Red], &["Elemental"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Trample])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: size(),
                toughness: size(),
            },
        ))
}
