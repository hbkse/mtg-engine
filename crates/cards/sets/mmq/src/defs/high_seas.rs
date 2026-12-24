use crate::ids::HIGH_SEAS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// High Seas: Red creature spells and green creature spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIGH_SEAS, "High Seas", "{2}{U}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            // Two colors are "red or green".
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .color(Color::Red)
                .color(Color::Green),
            amount: 1,
        },
    ))
}
