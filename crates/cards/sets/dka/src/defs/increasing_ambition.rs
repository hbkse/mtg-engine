use crate::ids::INCREASING_AMBITION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Increasing Ambition: Search your library for a card and put that card into your hand. If this spell was cast from a graveyard, instead search your library for two cards and put those cards into your hand. Then shuffle.
// Flashback {7}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCREASING_AMBITION, "Increasing Ambition", "{4}{B}")
        .with_ability(Ability::flashback("{7}{B}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                Effect::search_library(ObjectFilter::card_in_library(), 2, CardDestination::Hand),
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
            ),
        )
}
