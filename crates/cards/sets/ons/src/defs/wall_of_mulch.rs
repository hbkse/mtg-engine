use crate::helpers::*;
use crate::ids::WALL_OF_MULCH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wall of Mulch: Defender (This creature can't attack.)
// {G}, Sacrifice a Wall: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_MULCH, "Wall of Mulch", "{1}{G}", &["Wall"], 0, 4)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Wall")),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{G}, Sacrifice a Wall: Draw a card."),
        )
}
