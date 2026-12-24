use crate::helpers::*;
use crate::ids::THRAXODEMON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thraxodemon: {3}, {T}, Sacrifice another creature or artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRAXODEMON, "Thraxodemon", "{1}{B}", &["Demon"], 2, 2).with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{3}, {T}, Sacrifice another creature or artifact: Draw a card."),
    )
}
