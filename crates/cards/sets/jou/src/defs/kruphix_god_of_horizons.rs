use crate::helpers::*;
use crate::ids::KRUPHIX_GOD_OF_HORIZONS;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::{Color, ManaType};

// Kruphix, God of Horizons: Indestructible
// As long as your devotion to green and blue is less than seven, Kruphix isn't a creature.
// You have no maximum hand size.
// If you would lose unspent mana, that mana becomes colorless instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRUPHIX_GOD_OF_HORIZONS,
        "Kruphix, God of Horizons",
        "{3}{G}{U}",
        &["God"],
        4,
        7,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Green, Color::Blue], 7))
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LoseUnspentMana { who: Who::You },
        instead: Instead::BecomeMana(ManaType::Colorless),
    }))
}
