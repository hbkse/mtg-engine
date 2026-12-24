use crate::ids::CONQUER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Conquer: Enchant land. You control enchanted land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONQUER,
        "Conquer",
        "{3}{R}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
