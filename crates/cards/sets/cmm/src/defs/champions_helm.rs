use crate::helpers::*;
use crate::ids::CHAMPIONS_HELM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Champion's Helm: Equipped creature gets +2/+2.
// As long as equipped creature is legendary, it has hexproof. (It can't be the target of spells or abilities your opponents control.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CHAMPIONS_HELM, "Champion's Helm", "{3}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
}
