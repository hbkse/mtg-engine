use crate::ids::THRILLING_ENCORE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thrilling Encore: Put onto the battlefield under your control all creature cards in all graveyards that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRILLING_ENCORE, "Thrilling Encore", "{4}{B}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .put_into_graveyard_from_battlefield_this_turn(),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
