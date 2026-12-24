use crate::helpers::*;
use crate::ids::BLOODFIRE_INFUSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Bloodfire Infusion: Enchant creature you control
// {R}, Sacrifice enchanted creature: This Aura deals damage equal to the sacrificed creature's power to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLOODFIRE_INFUSION,
        "Bloodfire Infusion",
        "{2}{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeMatching(ObjectFilter::attached())],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{R}, Sacrifice enchanted creature: This Aura deals damage equal to the sacrificed creature's power to each creature."),
    )
}
