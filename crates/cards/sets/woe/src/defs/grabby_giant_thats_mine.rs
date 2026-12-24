use crate::helpers::*;
use crate::ids::GRABBY_GIANT_THATS_MINE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Grabby Giant: Reach
// {2}{R}, Sacrifice an artifact or land: Draw a card.
// // That's Mine: Create a Treasure token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRABBY_GIANT_THATS_MINE,
        "Grabby Giant",
        "{3}{R}",
        &["Giant"],
        4,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Land])
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Sacrifice an artifact or land: Draw a card."),
    )
    .with_adventure(
        CardDefinition::instant(GRABBY_GIANT_THATS_MINE, "That's Mine", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
            ),
    )
}
