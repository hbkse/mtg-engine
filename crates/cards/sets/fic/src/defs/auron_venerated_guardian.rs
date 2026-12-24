use crate::ids::AURON_VENERATED_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Auron, Venerated Guardian: Vigilance
// Shooting Star — Whenever Auron attacks, put a +1/+1 counter on it. When you do, exile target creature defending player controls with power less than Auron's power until Auron leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURON_VENERATED_GUARDIAN,
        "Auron, Venerated Guardian",
        "{3}{W}",
        &["Human", "Spirit", "Samurai"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1).named("counters"),
                // Rule 603.12: "when you do" only if a counter was put on it.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::creature()
                                .controlled_by(ControllerFilter::DefendingPlayer)
                                .max_power_amount(Amount::Plus(
                                    Box::new(Amount::Quantity {
                                        of: Objects::This,
                                        what: Quantity::Power,
                                    }),
                                    -1,
                                )),
                        )],
                        effect: Box::new(Effect::Exile {
                            what: Objects::Target(0),
                            until_source_leaves: true,
                        }),
                    },
                ),
            ]),
        )
        .with_text("Shooting Star — Whenever Auron attacks, put a +1/+1 counter on it. When you do, exile target creature defending player controls with power less than Auron's power until Auron leaves the battlefield."),
    )
}
