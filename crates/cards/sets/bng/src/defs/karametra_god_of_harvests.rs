use crate::helpers::*;
use crate::ids::KARAMETRA_GOD_OF_HARVESTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Karametra, God of Harvests: Indestructible
// As long as your devotion to green and white is less than seven, Karametra isn't a creature.
// Whenever you cast a creature spell, you may search your library for a Forest or Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARAMETRA_GOD_OF_HARVESTS,
        "Karametra, God of Harvests",
        "{3}{G}{W}",
        &["God"],
        6,
        7,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Green, Color::White], 7))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Forest").subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            },
        )
        .with_text("Whenever you cast a creature spell, you may search your library for a Forest or Plains card, put it onto the battlefield tapped, then shuffle."),
    )
}
