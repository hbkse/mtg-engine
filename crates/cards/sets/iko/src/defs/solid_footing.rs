use crate::ids::SOLID_FOOTING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Solid Footing: Flash
// Enchant creature
// Enchanted creature gets +1/+1.
// As long as enchanted creature has vigilance, it assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SOLID_FOOTING,
        "Solid Footing",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature().with_keyword(Keyword::Vigilance),
        },
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::attached(),
        },
    ))
}
