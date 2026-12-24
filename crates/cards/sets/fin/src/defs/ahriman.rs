use crate::helpers::*;
use crate::ids::AHRIMAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ahriman: Flying, deathtouch
// {3}, Sacrifice another creature or artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AHRIMAN, "Ahriman", "{2}{B}", &["Eye", "Horror"], 2, 2)
        .with_keywords(&[Flying, Deathtouch])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::SacrificeMatching(artifact_or_creature().other()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, Sacrifice another creature or artifact: Draw a card."),
        )
}
