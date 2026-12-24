use crate::ids::SPIRIT_MANTLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spirit Mantle: Enchant creature
// Enchanted creature gets +1/+1 and has protection from creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIRIT_MANTLE,
        "Spirit Mantle",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // Rule 702.16: protection from creatures.
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        )),
    }))
}
