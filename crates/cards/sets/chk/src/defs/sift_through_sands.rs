use crate::helpers::*;
use crate::ids::SIFT_THROUGH_SANDS;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Sift Through Sands: Draw two cards, then discard a card.
// If you've cast a spell named Peer Through Depths and a spell named Reach Through Mists this turn, you may search your library for a card named The Unspeakable, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let cast = |name: &str| {
        Condition::happened_this_turn(EventFilter::cast(
            Who::You,
            ObjectFilter::spell().named(name),
        ))
    };
    CardDefinition::instant(SIFT_THROUGH_SANDS, "Sift Through Sands", "{1}{U}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                discard(1),
                Effect::when(
                    Condition::All(vec![
                        cast("Peer Through Depths"),
                        cast("Reach Through Mists"),
                    ]),
                    Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::card_in_library().named("The Unspeakable"),
                            1,
                            CardDestination::Battlefield,
                        )),
                    },
                ),
            ]),
        )
}
