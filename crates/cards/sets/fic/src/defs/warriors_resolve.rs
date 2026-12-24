use crate::helpers::*;
use crate::ids::WARRIORS_RESOLVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Warrior's Resolve: Creatures you control have training. (Whenever a creature you control attacks with another creature with greater power, put a +1/+1 counter on the creature with lesser power.)
// At the beginning of your end step, if you control a creature with a +1/+1 counter on it that attacked this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARRIORS_RESOLVE, "Warrior's Resolve", "{2}{W}")
        .with_ability(have(creatures_you_control(), Ability::training()))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                you_control_one(
                    ObjectFilter::creature()
                        .with_counter(CounterKind::PlusOnePlusOne)
                        .attacked_this_turn(),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your end step, if you control a creature with a +1/+1 counter on it that attacked this turn, draw a card."),
        )
}
