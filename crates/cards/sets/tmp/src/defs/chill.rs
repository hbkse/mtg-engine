use crate::ids::CHILL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Chill: Red spells cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHILL, "Chill", "{1}{U}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().color(Color::Red),
            amount: 2,
        },
    ))
}
