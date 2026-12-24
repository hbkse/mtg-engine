use crate::helpers::*;
use crate::ids::SHARDMAGES_RESCUE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Shardmage's Rescue: Flash
// Enchant creature you control
// As long as this Aura entered this turn, enchanted creature has hexproof.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHARDMAGES_RESCUE,
        "Shardmage's Rescue",
        "{W}",
        creatures_you_control(),
    )
    .with_keywords(&[Flash])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
