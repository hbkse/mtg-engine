use crate::helpers::*;
use crate::ids::THE_REAPER_KING_NO_MORE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// The Reaper, King No More: When The Reaper enters, put a -1/-1 counter on each of up to two target creatures.
// Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may put that card onto the battlefield under your control. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_REAPER_KING_NO_MORE,
        "The Reaper, King No More",
        "{2/B}{2/R}{2/G}",
        &["Scarecrow"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            put_counters(Objects::EachTarget, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("When The Reaper enters, put a -1/-1 counter on each of up to two target creatures."),
    )
    .with_ability(
        // The card is judged as it last existed (rule 603.10a).
        Ability::triggered(
            Trigger::dies(opponents_creature().with_counter(CounterKind::MinusOneMinusOne)),
            vec![],
            // Rule 603.2h: used up for the turn only if it's done.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::put_onto_battlefield(Objects::Triggering),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may put that card onto the battlefield under your control. Do this only once each turn."),
    )
}
