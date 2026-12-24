use crate::ids::HOLY_MANTLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Holy Mantle: Enchant creature
// Enchanted creature gets +2/+2 and has protection from creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOLY_MANTLE,
        "Holy Mantle",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        )),
    }))
}
