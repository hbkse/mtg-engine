use crate::helpers::*;
use crate::ids::MASTERS_GUIDANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master's Guidance: Whenever you attack with two or more legendary creatures, put a +1/+1 counter on each of up to two target attacking creatures.
// At the beginning of your end step, if you control a creature with power 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MASTERS_GUIDANCE, "Master's Guidance", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(
                    Who::You,
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                    2,
                ),
                vec![
                    TargetSpec::object(ObjectFilter::creature().attacking())
                        .up_to(Amount::Fixed(2)),
                ],
                plus_one_counter_on(Objects::EachTarget),
            )
            .with_text("Whenever you attack with two or more legendary creatures, put a +1/+1 counter on each of up to two target attacking creatures."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                you_control_one(creatures_you_control().min_power(4)),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your end step, if you control a creature with power 4 or greater, draw a card."),
        )
}
