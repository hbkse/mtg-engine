use crate::ids::ARENA_RECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Arena Rector: When this creature dies, you may exile it. If you do, search your library for a planeswalker card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARENA_RECTOR,
        "Arena Rector",
        "{3}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This),
                    // "If you do": it was exiled by this resolution.
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        Effect::search_library(
                            ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
                            1,
                            CardDestination::Battlefield,
                        ),
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. If you do, search your library for a planeswalker card, put it onto the battlefield, then shuffle."),
    )
}
