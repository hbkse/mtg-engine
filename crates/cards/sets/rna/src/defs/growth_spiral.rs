use crate::ids::GROWTH_SPIRAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Growth Spiral: Draw a card. You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GROWTH_SPIRAL, "Growth Spiral", "{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
