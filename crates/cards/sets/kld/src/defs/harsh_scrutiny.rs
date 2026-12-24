use crate::ids::HARSH_SCRUTINY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harsh Scrutiny: Target opponent reveals their hand. You choose a creature card from it. That player discards that card. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARSH_SCRUTINY, "Harsh Scrutiny", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::scry(1),
        ]),
    )
}
