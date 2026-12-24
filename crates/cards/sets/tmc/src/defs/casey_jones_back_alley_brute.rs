use crate::helpers::*;
use crate::ids::CASEY_JONES_BACK_ALLEY_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Casey Jones, Back Alley Brute: Menace
// Whenever Casey Jones attacks, put a +1/+1 counter on target attacking creature.
// Whenever you put one or more +1/+1 counters on a creature you control, Casey Jones deals that much damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASEY_JONES_BACK_ALLEY_BRUTE,
        "Casey Jones, Back Alley Brute",
        "{3}{R}",
        &["Human", "Berserker"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            plus_counter(0),
        )
        .with_text("Whenever Casey Jones attacks, put a +1/+1 counter on target attacking creature."),
    )
    .with_ability(
        // Rules 603.2c / 122.6: once for each creature, "that much" being
        // the counters put on it at once.
        Ability::triggered(
            Trigger::counters_put(
                creatures_you_control(),
                CounterKind::PlusOnePlusOne,
                Who::You,
            ),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you put one or more +1/+1 counters on a creature you control, Casey Jones deals that much damage to target opponent."),
    )
}
