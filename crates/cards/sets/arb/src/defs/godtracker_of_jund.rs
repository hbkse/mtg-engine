use crate::helpers::*;
use crate::ids::GODTRACKER_OF_JUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Godtracker of Jund: Whenever a creature you control with power 5 or greater enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GODTRACKER_OF_JUND, "Godtracker of Jund", "{1}{R}{G}", &["Elf", "Shaman"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().min_power(5)),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
                },
            )
            .with_text("Whenever a creature you control with power 5 or greater enters, you may put a +1/+1 counter on this creature."),
        )
}
