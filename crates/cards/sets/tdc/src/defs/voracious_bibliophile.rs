use crate::helpers::*;
use crate::ids::VORACIOUS_BIBLIOPHILE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Voracious Bibliophile: Flying, vigilance
// Whenever you cast a spell with one or more targets, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_BIBLIOPHILE,
        "Voracious Bibliophile",
        "{3}{U}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().targeting(ObjectFilter::in_zone(FilterZone::Any)),
                ObjectFilter::spell().targeting_player(ControllerFilter::Any),
            ])),
            vec![],
            // Rules 601.2c, 601.2i: the objects and players it targeted as
            // it was cast, each once (Hinata, Dawn-Crowned's ruling).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::count_this_turn(
                    EventFilter::new(EventKind::Targeted)
                        .source(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with(Predicate::Is(Objects::Triggering)),
                        )
                        .with(EventPredicate::CastBefore(Objects::Triggering)),
                ),
            },
        )
        .with_text("Whenever you cast a spell with one or more targets, draw that many cards."),
    )
}
