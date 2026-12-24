use crate::ids::STINGING_VITRIOL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stinging Vitriol: Stinging Vitriol deals 2 damage to target opponent. That player reveals their hand. You choose a nonland card from it. They discard that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STINGING_VITRIOL, "Stinging Vitriol", "{B}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // Rule 701.9a: the chosen card is discarded.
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
        ]),
    )
}
