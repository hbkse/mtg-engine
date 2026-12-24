use crate::ids::HEROS_HEIRLOOM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hero's Heirloom: Equipped creature gets +2/+1.
// As long as equipped creature is legendary, it has trample and haste.
// Equip {2}
pub fn card() -> CardDefinition {
    let legendary_equipped = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
    };
    let grant = |keyword: Keyword| {
        Ability::as_long_as(
            legendary_equipped(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::artifact(HEROS_HEIRLOOM, "Hero's Heirloom", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(grant(Keyword::Trample))
        .with_ability(grant(Keyword::Haste))
        .with_ability(Ability::equip("{2}"))
}
