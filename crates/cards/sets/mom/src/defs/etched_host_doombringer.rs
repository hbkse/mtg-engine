use crate::ids::ETCHED_HOST_DOOMBRINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Etched Host Doombringer: When this creature enters, choose one —
// • Target opponent loses 2 life and you gain 2 life.
// • Choose target battle. If an opponent protects it, remove three defense counters from it. Otherwise, put three defense counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETCHED_HOST_DOOMBRINGER,
        "Etched Host Doombringer",
        "{4}{B}",
        &["Phyrexian", "Demon"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::LoseLife {
                            player: PlayerRef::Target(0),
                            amount: Amount::Fixed(2),
                        },
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Fixed(2),
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Battle),
                    )],
                    // Rule 310.9e: "if an opponent protects it", as this
                    // resolves.
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent()
                                .protected_by(ControllerFilter::Opponent),
                        },
                        Effect::RemoveCounters {
                            from: Objects::Target(0),
                            counter: CounterKind::defense(),
                            count: Amount::Fixed(3),
                        },
                        Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::defense(),
                            count: Amount::Fixed(3),
                        },
                    ),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Target opponent loses 2 life and you gain 2 life.\n• Choose target battle. If an opponent protects it, remove three defense counters from it. Otherwise, put three defense counters on it."),
    )
}
