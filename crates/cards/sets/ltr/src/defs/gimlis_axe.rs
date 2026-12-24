use crate::ids::GIMLIS_AXE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gimli's Axe: Equipped creature gets +3/+0.
// As long as equipped creature is legendary, it has menace. (It can't be blocked except by two or more creatures.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GIMLIS_AXE, "Gimli's Axe", "{2}{R}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Menace)),
            },
        ))
}
