use crate::helpers::*;
use crate::ids::GIRDER_GOONS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Girder Goons: When this creature dies, create a tapped 2/2 black Rogue creature token.
// Blitz {3}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIRDER_GOONS,
        "Girder Goons",
        "{4}{B}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::when_dies(
            Effect::create_tokens(token("snc", token_ids::ROGUE), 1).tokens_tapped(),
        )
        .with_text("When this creature dies, create a tapped 2/2 black Rogue creature token."),
    )
    .blitz("{3}{B}")
}
