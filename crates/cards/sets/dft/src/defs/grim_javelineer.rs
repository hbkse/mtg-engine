use crate::ids::GRIM_JAVELINEER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Javelineer: Whenever you attack, target attacking creature gets +1/+0 until end of turn. When that creature dies this turn, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_JAVELINEER,
        "Grim Javelineer",
        "{2}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                // Rule 603.7b: a delayed trigger that lasts this turn.
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::surveil(1),
                )
                .this_turn(),
            ]),
        )
        .with_text("Whenever you attack, target attacking creature gets +1/+0 until end of turn. When that creature dies this turn, surveil 1."),
    )
}
