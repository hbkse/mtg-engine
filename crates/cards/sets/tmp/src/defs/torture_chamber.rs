use crate::helpers::*;
use crate::ids::TORTURE_CHAMBER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Torture Chamber: At the beginning of your upkeep, put a pain counter on this artifact.
// At the beginning of your end step, this artifact deals damage to you equal to the number of pain counters on it.
// {1}, {T}, Remove all pain counters from this artifact: It deals damage to target creature equal to the number of pain counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TORTURE_CHAMBER, "Torture Chamber", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("pain"), 1),
            )
            .with_text("At the beginning of your upkeep, put a pain counter on this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("pain")),
                    },
                },
            )
            .with_text("At the beginning of your end step, this artifact deals damage to you equal to the number of pain counters on it."),
        )
        .with_ability(
            all_counters_ability(
                vec![mana("{1}"), Cost::Tap, Cost::RemoveXCounters(named("pain"))],
                named("pain"),
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("{1}, {T}, Remove all pain counters from this artifact: It deals damage to target creature equal to the number of pain counters removed this way."),
        )
}
