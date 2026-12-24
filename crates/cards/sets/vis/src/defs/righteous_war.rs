use crate::helpers::*;
use crate::ids::RIGHTEOUS_WAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Righteous War: White creatures you control have protection from black.
// Black creatures you control have protection from white.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIGHTEOUS_WAR, "Righteous War", "{1}{W}{B}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().color(Color::White),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
            )),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().color(Color::Black),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
            )),
        }))
}
