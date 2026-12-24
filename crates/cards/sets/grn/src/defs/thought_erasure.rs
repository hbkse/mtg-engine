use crate::ids::THOUGHT_ERASURE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thought Erasure: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THOUGHT_ERASURE, "Thought Erasure", "{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::surveil(1),
        ]),
    )
}
