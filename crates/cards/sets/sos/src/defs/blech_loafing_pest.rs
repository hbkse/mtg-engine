use crate::ids::BLECH_LOAFING_PEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Blech, Loafing Pest: Whenever you gain life, put a +1/+1 counter on each Pest, Bat, Insect, Snake, and Spider you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLECH_LOAFING_PEST, "Blech, Loafing Pest", "{1}{B}{G}", &["Pest"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Pest")
                            .subtype("Bat")
                            .subtype("Insect")
                            .subtype("Snake")
                            .subtype("Spider")
                            .you_control(),
                    ),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you gain life, put a +1/+1 counter on each Pest, Bat, Insect, Snake, and Spider you control."),
        )
}
