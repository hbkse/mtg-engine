use crate::ids::TOOTH_AND_NAIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Tooth and Nail: Choose one —
// • Search your library for up to two creature cards, reveal them, put them into your hand, then shuffle.
// • Put up to two creature cards from your hand onto the battlefield.
// Entwine {2}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOOTH_AND_NAIL, "Tooth and Nail", "{5}{G}{G}")
        .modal(vec![
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    2,
                    CardDestination::Hand,
                ),
            ),
            (
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ])
        .with_ability(Ability::entwine("{2}"))
}
