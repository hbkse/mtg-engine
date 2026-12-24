use crate::helpers::*;
use crate::ids::TEYSA_OPULENT_OLIGARCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Teysa, Opulent Oligarch: Deathtouch
// At the beginning of your end step, investigate for each opponent who lost life this turn.
// Whenever a Clue you control is put into a graveyard from the battlefield, create a 1/1 white and black Spirit creature token with flying. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYSA_OPULENT_OLIGARCH,
        "Teysa, Opulent Oligarch",
        "{1}{W}{B}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Repeat {
                times: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::Happened {
                        event: EventFilter::new(EventKind::LifeLost)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    }),
                },
                effect: Box::new(Effect::investigate()),
            },
        )
        .with_text("At the beginning of your end step, investigate for each opponent who lost life this turn."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().subtype("Clue").you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::create_tokens(token("mkm", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
        )
        .with_text("Whenever a Clue you control is put into a graveyard from the battlefield, create a 1/1 white and black Spirit creature token with flying. This ability triggers only once each turn."),
    )
}
