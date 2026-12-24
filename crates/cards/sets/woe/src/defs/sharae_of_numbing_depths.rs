use crate::helpers::*;
use crate::ids::SHARAE_OF_NUMBING_DEPTHS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sharae of Numbing Depths: When Sharae enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Whenever you tap one or more untapped creatures your opponents control, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARAE_OF_NUMBING_DEPTHS,
        "Sharae of Numbing Depths",
        "{2}{W}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When Sharae enters, tap target creature an opponent controls and put a stun counter on it."),
    )
    // Rule 701.26a: a permanent that becomes tapped was untapped; "you
    // tap" is the player who tapped it.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::creature().opponent_controls())
                    .with(EventPredicate::CauseControlledBy(Who::You)),
            ),
            vec![],
            Effect::draw(1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever you tap one or more untapped creatures your opponents control, draw a card. This ability triggers only once each turn."),
    )
}
