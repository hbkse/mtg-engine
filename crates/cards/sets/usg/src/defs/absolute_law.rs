use crate::ids::ABSOLUTE_LAW;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Absolute Law: All creatures have protection from red.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ABSOLUTE_LAW, "Absolute Law", "{1}{W}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
            )),
        }),
    )
}
