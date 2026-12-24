use crate::helpers::*;
use crate::ids::THE_IMMORTAL_SUN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Immortal Sun: Players can't activate planeswalkers' loyalty abilities.
// At the beginning of your draw step, draw an additional card.
// Spells you cast cost {1} less to cast.
// Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_IMMORTAL_SUN, "The Immortal Sun", "{6}")
        .legendary()
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(planeswalker()).only_loyalty_abilities(),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your draw step, draw an additional card."),
        )
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
