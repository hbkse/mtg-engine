use crate::helpers::*;
use crate::ids::GENEROUS_VISITOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Generous Visitor: Whenever you cast an enchantment spell, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENEROUS_VISITOR,
        "Generous Visitor",
        "{G}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text(
            "Whenever you cast an enchantment spell, put a +1/+1 counter on target creature.",
        ),
    )
}
