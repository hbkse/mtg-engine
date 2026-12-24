use crate::ids::MENTAL_JOURNEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mental Journey: Draw three cards.
// Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENTAL_JOURNEY, "Mental Journey", "{4}{U}{U}")
        .spell(vec![], Effect::draw(3))
        .with_ability(Ability::typecycling("Basic land", "{1}{U}"))
}
