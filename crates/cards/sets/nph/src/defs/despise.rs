use crate::ids::DESPISE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Despise: Target opponent reveals their hand. You choose a creature or planeswalker card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESPISE, "Despise", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::look_at_hand(mtg_engine_core::target::ControllerFilter::TargetPlayer(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Creature, CardType::Planeswalker]),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
