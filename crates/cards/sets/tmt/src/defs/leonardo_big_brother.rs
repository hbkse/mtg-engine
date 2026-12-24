use crate::helpers::*;
use crate::ids::LEONARDO_BIG_BROTHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leonardo, Big Brother: Sneak {W} (You may cast this spell for {W} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Leonardo gets +1/+0 for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONARDO_BIG_BROTHER,
        "Leonardo, Big Brother",
        "{2}{W}",
        &["Mutant", "Ninja", "Turtle"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{W}"))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creatures_you_control().other()),
        toughness: 0.into(),
    }))
}
