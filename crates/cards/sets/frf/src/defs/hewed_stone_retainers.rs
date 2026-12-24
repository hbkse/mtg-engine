use crate::ids::HEWED_STONE_RETAINERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hewed Stone Retainers: Cast this spell only if you've cast another spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEWED_STONE_RETAINERS,
        "Hewed Stone Retainers",
        "{3}",
        &["Golem"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    // Rule 601.3: checked as it's cast, before this spell counts.
    .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
        amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
        n: 1,
    }))
}
