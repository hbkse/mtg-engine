use crate::helpers::*;
use crate::ids::MYSTIC_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mystic Enforcer: Protection from black
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_ENFORCER,
        "Mystic Enforcer",
        "{2}{G}{W}",
        &["Human", "Nomad", "Mystic"],
        3,
        3,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
