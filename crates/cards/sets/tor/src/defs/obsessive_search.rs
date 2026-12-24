use crate::ids::OBSESSIVE_SEARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Obsessive Search: Draw a card.
// Madness {U} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBSESSIVE_SEARCH, "Obsessive Search", "{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::madness("{U}"))
}
