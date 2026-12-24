use crate::helpers::*;
use crate::ids::THIRST_FOR_KNOWLEDGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Thirst for Knowledge: Draw three cards. Then discard two cards unless you discard an artifact card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THIRST_FOR_KNOWLEDGE, "Thirst for Knowledge", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            // Rule 701.9a: an artifact card put from hand into the
            // graveyard this way is discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                discard(2),
            ),
        ]),
    )
}
