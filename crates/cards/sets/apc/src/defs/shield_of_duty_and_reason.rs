use crate::ids::SHIELD_OF_DUTY_AND_REASON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shield of Duty and Reason: Enchant creature
// Enchanted creature has protection from green and from blue.
pub fn card() -> CardDefinition {
    let protection = |c: Color| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(c),
            )),
        })
    };
    CardDefinition::aura(
        SHIELD_OF_DUTY_AND_REASON,
        "Shield of Duty and Reason",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(protection(Color::Green))
    .with_ability(protection(Color::Blue))
}
