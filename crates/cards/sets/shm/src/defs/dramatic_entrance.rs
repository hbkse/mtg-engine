use crate::ids::DRAMATIC_ENTRANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dramatic Entrance: You may put a green creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAMATIC_ENTRANCE, "Dramatic Entrance", "{3}{G}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand()
                .with_type(CardType::Creature)
                .color(Color::Green),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
