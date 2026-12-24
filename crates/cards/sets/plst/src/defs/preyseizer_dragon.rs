use crate::ids::PREYSEIZER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Preyseizer Dragon: Flying
// Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
// Whenever this creature attacks, it deals damage to any target equal to the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREYSEIZER_DRAGON,
        "Preyseizer Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::devour(2))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("Whenever this creature attacks, it deals damage to any target equal to the number of +1/+1 counters on this creature."),
    )
}
