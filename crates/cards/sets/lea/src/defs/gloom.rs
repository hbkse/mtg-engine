use crate::ids::GLOOM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gloom: White spells cost {3} more to cast. Activated abilities of white
// enchantments cost {3} more to activate.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLOOM, "Gloom", "{2}{B}")
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().color(Color::White),
            amount: 3,
        }))
        .with_ability(Ability::Static(StaticAbility::activation_cost_increase(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .color(Color::White),
            "{3}",
        )))
}
