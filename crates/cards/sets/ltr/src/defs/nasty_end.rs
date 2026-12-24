use crate::helpers::*;
use crate::ids::NASTY_END;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nasty End: As an additional cost to cast this spell, sacrifice a creature.
// Draw two cards. If the sacrificed creature was legendary, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NASTY_END, "Nasty End", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            // Rule 608.2h: whether it was legendary as it last existed.
            Effect::if_else(
                Condition::Matches {
                    what: Objects::PermanentsPaidForCost,
                    filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
                },
                Effect::draw(3),
                Effect::draw(2),
            ),
        )
}
