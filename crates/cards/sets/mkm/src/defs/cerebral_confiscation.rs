use crate::helpers::discard_for;
use crate::ids::CEREBRAL_CONFISCATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cerebral Confiscation: Choose one —
// • Target opponent discards two cards.
// • Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CEREBRAL_CONFISCATION, "Cerebral Confiscation", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            discard_for(2, PlayerRef::Target(0)),
        ),
        (
            vec![TargetSpec::opponent()],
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
        ),
    ])
}
