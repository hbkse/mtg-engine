use crate::helpers::*;
use crate::ids::UNCHAINED_BERSERKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Unchained Berserker: Protection from white.
// This creature gets +2/+0 as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNCHAINED_BERSERKER,
        "Unchained Berserker",
        "{1}{R}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
