use crate::ids::ABSOLUTE_GRACE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Absolute Grace: All creatures have protection from black.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ABSOLUTE_GRACE, "Absolute Grace", "{1}{W}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
            )),
        }),
    )
}
