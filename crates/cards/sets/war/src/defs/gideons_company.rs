use crate::helpers::*;
use crate::ids::GIDEONS_COMPANY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon's Company: Whenever you gain life, put two +1/+1 counters on this creature.
// {3}{W}: Put a loyalty counter on target Gideon planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIDEONS_COMPANY,
        "Gideon's Company",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever you gain life, put two +1/+1 counters on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Gideon"),
            )],
            put_counters(Objects::Target(0), CounterKind::Loyalty, 1),
        )
        .with_text("{3}{W}: Put a loyalty counter on target Gideon planeswalker."),
    )
}
