use crate::ids::LESSONS_FROM_LIFE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Lessons from Life: Draw three cards. You may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LESSONS_FROM_LIFE, "Lessons from Life", "{2}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
