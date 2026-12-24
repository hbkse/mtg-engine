use crate::ids::RENDER_SPEECHLESS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Render Speechless: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// Put two +1/+1 counters on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RENDER_SPEECHLESS, "Render Speechless", "{2}{W}{B}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::PutCounters {
                on: Objects::Target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
