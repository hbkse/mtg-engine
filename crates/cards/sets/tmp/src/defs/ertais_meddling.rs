use crate::helpers::*;
use crate::ids::ERTAIS_MEDDLING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Ertai's Meddling: X can't be 0.
// Target spell's controller exiles it with X delay counters on it.
// At the beginning of each of that player's upkeeps, if that card is exiled, remove a delay counter from it. If the card has no delay counters on it, the player puts it onto the stack as a copy of the original spell.
pub fn card() -> CardDefinition {
    let exiled = || Condition::Matches {
        what: Objects::named("exiled"),
        filter: ObjectFilter::card_in_exile(),
    };
    CardDefinition::instant(ERTAIS_MEDDLING, "Ertai's Meddling", "{X}{U}")
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: Amount::X,
            n: 1,
        }))
        // Rules 603.7b / 603.4: each of their upkeeps for the rest of the game, only
        // while the card is still in exile.
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::ExileRememberingSpell(Objects::Target(0)).named("exiled"),
                Effect::when(
                    exiled(),
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::named("exiled"),
                            counter: named("delay"),
                            count: Amount::X,
                        },
                        Effect::delayed(
                            DelayedAt::WheneverForRestOfGame(Box::new(Trigger::While {
                                trigger: Box::new(Trigger::step_begins_of(
                                    Step::Upkeep,
                                    PlayerRef::ControllerOfTarget(0),
                                )),
                                condition: exiled(),
                            })),
                            Effect::seq(vec![
                                Effect::RemoveCounters {
                                    from: Objects::named("exiled"),
                                    counter: named("delay"),
                                    count: Amount::Fixed(1),
                                },
                                Effect::when(
                                    Condition::Matches {
                                        what: Objects::named("exiled"),
                                        filter: ObjectFilter::card_in_exile().with(Predicate::Not(
                                            Box::new(Predicate::Counter(named("delay"))),
                                        )),
                                    },
                                    Effect::PutOnStackAsRememberedSpell {
                                        card: Objects::named("exiled"),
                                        player: PlayerRef::Triggering,
                                    },
                                ),
                            ]),
                        ),
                    ]),
                ),
            ]),
        )
}
