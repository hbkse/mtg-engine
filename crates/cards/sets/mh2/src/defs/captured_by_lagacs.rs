use crate::ids::CAPTURED_BY_LAGACS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captured by Lagacs: Enchant creature
// Enchanted creature can't attack or block.
// When this Aura enters, support 2. (Put a +1/+1 counter on each of up to two target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPTURED_BY_LAGACS,
        "Captured by Lagacs",
        "{1}{G}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        // Rule 701.41a: "other" creatures, on a permanent.
        Ability::triggered(
            Trigger::this_enters(),
            TargetSpec::support(2, true),
            Effect::support(2),
        )
        .with_text("When this Aura enters, support 2."),
    )
}
