use crate::helpers::*;
use crate::ids::NILS_DISCIPLINE_ENFORCER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nils, Discipline Enforcer: At the beginning of your end step, for each player, put a +1/+1 counter on up to one target creature that player controls.
// Each creature with one or more counters on it can't attack you or planeswalkers you control unless its controller pays {X}, where X is the number of counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NILS_DISCIPLINE_ENFORCER,
        "Nils, Discipline Enforcer",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::creature().any_number().one_per_controller()],
            plus_one(Objects::EachTarget, 1),
        )
        .with_text("At the beginning of your end step, for each player, put a +1/+1 counter on up to one target creature that player controls."),
    )
    // Rules 508.1h / 107.3c: each attacker's own X.
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(
            ObjectFilter::creature().with_any_counter(),
            Who::You,
            cost("{X}"),
        )
        .or_planeswalkers()
        .with_x_is(Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::TotalCounters,
        }),
    ))
}
