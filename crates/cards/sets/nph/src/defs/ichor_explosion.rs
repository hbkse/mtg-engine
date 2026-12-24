use crate::ids::ICHOR_EXPLOSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ichor Explosion: As an additional cost to cast this spell, sacrifice a creature.
// All creatures get -X/-X until end of turn, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the sacrificed creature's power as it last existed.
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::PaidForCost,
                what: Quantity::Power,
            }),
            -1,
        )
    };
    CardDefinition::sorcery(ICHOR_EXPLOSION, "Ichor Explosion", "{5}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: x(),
                toughness: x(),
            },
        )
}
