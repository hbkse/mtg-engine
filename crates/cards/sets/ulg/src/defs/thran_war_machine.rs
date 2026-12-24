use crate::ids::THRAN_WAR_MACHINE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Thran War Machine: Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRAN_WAR_MACHINE,
        "Thran War Machine",
        "{4}",
        &["Construct"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::echo("{4}"))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
