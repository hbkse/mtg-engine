use crate::ids::SQUEEZE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Squeeze: Sorcery spells cost {3} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SQUEEZE, "Squeeze", "{3}{U}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().with_type(CardType::Sorcery),
            amount: 3,
        },
    ))
}
