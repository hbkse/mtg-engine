use crate::helpers::*;
use crate::ids::UTHROS_SCANSHIP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Uthros Scanship: When this Spacecraft enters, draw two cards, then discard a card.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UTHROS_SCANSHIP, "Uthros Scanship", "{3}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::draw(2), discard(1)]))
                .with_text("When this Spacecraft enters, draw two cards, then discard a card."),
        )
        .with_ability(Ability::station())
        .station_symbol(8, vec![Ability::Keyword(Keyword::Flying)], true)
}
