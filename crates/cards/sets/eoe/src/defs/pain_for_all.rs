use crate::ids::PAIN_FOR_ALL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pain for All: Enchant creature you control
// When this Aura enters, enchanted creature deals damage equal to its power to any other target.
// Whenever enchanted creature is dealt damage, it deals that much damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PAIN_FOR_ALL,
        "Pain for All",
        "{2}{R}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_other_target(ObjectFilter::attached())],
            Effect::DealDamage {
                from: Objects::Attached,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Attached,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this Aura enters, enchanted creature deals damage equal to its power to any other target."),
    )
    .with_ability(
        // "it", as it last existed if the damage destroyed it (rule 608.2h).
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature is dealt damage, it deals that much damage to each opponent."),
    )
}
