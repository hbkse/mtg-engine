use crate::helpers::*;
use crate::ids::MIGRATORY_ROUTE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Migratory Route: Create four 1/1 white Bird creature tokens with flying.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIGRATORY_ROUTE, "Migratory Route", "{3}{W}{U}")
        .spell(
            vec![],
            Effect::create_tokens(token("c16", token_ids::BIRD_1_1_WHITE), 4),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
