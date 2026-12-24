use crate::ids::DEEP_GNOME_TERRAMANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Deep Gnome Terramancer: Flash
// Mold Earth — Whenever one or more lands enter under an opponent's control without being played, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_GNOME_TERRAMANCER,
        "Deep Gnome Terramancer",
        "{1}{W}",
        &["Gnome", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    // Rule 603.2h: once it has been done this turn, it doesn't trigger.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls()
                    // Rule 305.1: not one that was played.
                    .with(Predicate::Not(Box::new(Predicate::PlayedBy(
                        ControllerFilter::Any,
                    )))),
            )),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::search_library(
                        ObjectFilter::card_in_library().subtype("Plains"),
                        1,
                        CardDestination::BattlefieldTapped,
                    ),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Mold Earth — Whenever one or more lands enter under an opponent's control without being played, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle. Do this only once each turn."),
    )
}
