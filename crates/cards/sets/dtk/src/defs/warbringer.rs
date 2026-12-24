use crate::ids::WARBRINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::action::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Warbringer: Dash costs you pay cost {2} less (as long as this creature is on the battlefield).
// Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARBRINGER,
        "Warbringer",
        "{3}{R}",
        &["Orc", "Berserker"],
        3,
        3,
    )
    // Rules 118.7a, 601.2b: spells cast for their dash cost.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with(Predicate::AlternativeCostPaid(AlternativeCost::Dash)),
        amount: 2,
        per: None,
    }))
    .dash("{2}{R}")
}
