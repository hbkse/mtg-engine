use crate::ids::MONSTROUS_EMERGENCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Monstrous Emergence: As an additional cost to cast this spell, choose a creature you control or reveal a creature card from your hand.
// Monstrous Emergence deals damage equal to the power of the creature you chose or the card you revealed to target creature.
// Rule 701.4a: the cost is beholding a creature, which the spell refers to
// as the object chosen for its cost (its power as it is or last existed,
// 608.2h).
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONSTROUS_EMERGENCE, "Monstrous Emergence", "{1}{G}")
        .with_ability(Ability::AdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::ChosenForCost,
                    what: Quantity::Power,
                },
            },
        )
}
