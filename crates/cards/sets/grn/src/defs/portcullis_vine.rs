use crate::helpers::*;
use crate::ids::PORTCULLIS_VINE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Portcullis Vine: Defender (This creature can't attack.)
// {2}, {T}, Sacrifice a creature with defender: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PORTCULLIS_VINE,
        "Portcullis Vine",
        "{G}",
        &["Plant", "Wall"],
        0,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().with_keyword(Defender)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, {T}, Sacrifice a creature with defender: Draw a card."),
    )
}
