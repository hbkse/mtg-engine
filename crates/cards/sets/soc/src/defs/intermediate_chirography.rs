use crate::helpers::*;
use crate::ids::INTERMEDIATE_CHIROGRAPHY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Intermediate Chirography: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, create a 2/1 white and black Inkling creature token with flying.
// {1}{B}: Level 2
// Whenever you lose life for the first time each turn, put a +1/+1 counter on target creature you control.
// {2}{B}: Level 3
// At the beginning of each end step, if a modified creature died under your control this turn, create a 2/1 white and black Inkling creature token with flying. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    let inkling = || Effect::create_tokens(token("soc", token_ids::INKLING_2_1_WHITE_BLACK), 1);
    CardDefinition::class(INTERMEDIATE_CHIROGRAPHY, "Intermediate Chirography", "{1}{B}")
        .with_ability(
            Ability::when_enters(inkling())
                .with_text("When this Class enters, create a 2/1 white and black Inkling creature token with flying."),
        )
        .class_level(
            2,
            "{1}{B}",
            vec![Ability::triggered(
                Trigger::On(EventFilter::life_lost(Who::You).nth(1)),
                vec![TargetSpec::object(creatures_you_control())],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Whenever you lose life for the first time each turn, put a +1/+1 counter on target creature you control.")],
        )
        .class_level(
            3,
            "{2}{B}",
            vec![Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                // Rules 700.9 / 603.10a: modified, and under your control, as
                // it last existed on the battlefield.
                Condition::happened_this_turn(EventFilter::dies(
                    creatures_you_control().modified(true),
                )),
                vec![],
                inkling(),
            )
            .with_text("At the beginning of each end step, if a modified creature died under your control this turn, create a 2/1 white and black Inkling creature token with flying.")],
        )
}
