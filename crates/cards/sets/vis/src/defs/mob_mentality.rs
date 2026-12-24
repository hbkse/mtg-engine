use crate::helpers::*;
use crate::ids::MOB_MENTALITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mob Mentality: Enchant creature
// Enchanted creature has trample.
// Whenever all non-Wall creatures you control attack, enchanted creature gets +X/+0 until end of turn, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOB_MENTALITY,
        "Mob Mentality",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::attack_with(
                    Who::You,
                    ObjectFilter::creature().not_subtype("Wall"),
                    1,
                )),
                condition: Condition::Not(Box::new(one_exists(
                    creatures_you_control()
                        .not_subtype("Wall")
                        .except(ObjectFilter::creature().attacking()),
                ))),
            },
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: count(ObjectFilter::creature().attacking()),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever all non-Wall creatures you control attack, enchanted creature gets +X/+0 until end of turn, where X is the number of attacking creatures."),
    )
}
