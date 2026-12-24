use crate::ids::LIGHT_OF_DAY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Light of Day: Black creatures can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHT_OF_DAY, "Light of Day", "{3}{W}").with_ability(
        // Rules 508.1c / 509.1b.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().color(Color::Black),
            restriction: Restriction::CantAttackOrBlock,
        }),
    )
}
