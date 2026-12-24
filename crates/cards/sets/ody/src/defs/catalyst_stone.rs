use crate::ids::CATALYST_STONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Catalyst Stone: Flashback costs you pay cost {2} less.
// Flashback costs your opponents pay cost {2} more.
pub fn card() -> CardDefinition {
    let flashback =
        || ObjectFilter::spell().with(Predicate::AlternativeCostPaid(AlternativeCost::Flashback));
    CardDefinition::artifact(CATALYST_STONE, "Catalyst Stone", "{2}")
        // Rules 118.7a, 601.2b: spells cast for their flashback cost.
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: flashback().you_control(),
            amount: 2,
            per: None,
        }))
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: flashback().opponent_controls(),
            amount: 2,
        }))
}
