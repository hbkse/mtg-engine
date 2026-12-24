use crate::helpers::*;
use crate::ids::LILIANAS_SCROUNGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Liliana's Scrounger: At the beginning of each end step, if a creature died this turn, you may put a loyalty counter on a Liliana planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_SCROUNGER,
        "Liliana's Scrounger",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::creature_died_this_turn(),
            vec![],
            // "You may": choosing none declines (rule 608.2d).
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: planeswalker().subtype("Liliana").you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::PutCounters {
                    on: Objects::named("chosen"),
                    counter: CounterKind::Loyalty,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("At the beginning of each end step, if a creature died this turn, you may put a loyalty counter on a Liliana planeswalker you control."),
    )
}
