use crate::helpers::*;
use crate::ids::BINDING_GRASP;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Binding Grasp: Enchant creature
// At the beginning of your upkeep, sacrifice this Aura unless you pay {1}{U}.
// You control enchanted creature.
// Enchanted creature gets +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BINDING_GRASP,
        "Binding Grasp",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 118.12: "unless you pay".
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this Aura unless you pay {1}{U}."),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
}
