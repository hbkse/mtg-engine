use crate::helpers::*;
use crate::ids::BROTHERHOOD_SPY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Brotherhood Spy: At the beginning of combat on your turn, if you control a legendary Assassin, this creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROTHERHOOD_SPY,
        "Brotherhood Spy",
        "{1}{U}",
        &["Human", "Assassin"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(
                ObjectFilter::permanent()
                    .subtype("Assassin")
                    .supertype(Supertype::Legendary)
                    .you_control(),
                1,
            ),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you control a legendary Assassin, this creature gets +1/+0 until end of turn and can't be blocked this turn."),
    )
}
