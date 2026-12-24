use crate::ids::SWAMPSNARE_TRAP;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Swampsnare Trap: This spell costs {1} less to cast if it targets a creature with flying.
// Enchant creature
// Enchanted creature gets -5/-3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SWAMPSNARE_TRAP,
        "Swampsnare Trap",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    // Rule 601.2f: the reduction reads the target chosen in 601.2c.
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(Condition::Matches {
            what: Objects::Target(0),
            filter: ObjectFilter::creature().with_keyword(Flying),
        }),
    })
    .with_ability(Ability::anthem(ObjectFilter::attached(), -5, -3))
}
