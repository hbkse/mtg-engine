use crate::ids::EARTH_SURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Earth Surge: Each land gets +2/+2 as long as it's a creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EARTH_SURGE, "Earth Surge", "{3}{G}").with_ability(Ability::anthem(
        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land])),
        2,
        2,
    ))
}
