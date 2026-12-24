use crate::helpers::*;
use crate::ids::TERRAMORPH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Terramorph: Search your library for a basic land card, put it onto the battlefield, then shuffle.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TERRAMORPH, "Terramorph", "{3}{G}")
        .with_keywords(&[Keyword::Rebound])
        .spell(vec![], search_basic_lands(1, CardDestination::Battlefield))
}
