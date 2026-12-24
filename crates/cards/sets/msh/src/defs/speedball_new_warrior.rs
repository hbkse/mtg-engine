use crate::ids::SPEEDBALL_NEW_WARRIOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Speedball, New Warrior: Whenever a player casts a spell that targets Speedball, he gets +2/+2 until end of turn. You may choose new targets for that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEEDBALL_NEW_WARRIOR,
        "Speedball, New Warrior",
        "{2}{U/R}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().targeting(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::ChangeAnyTargetsOfTarget { target: Objects::Triggering },
            ]),
        )
        .with_text("Whenever a player casts a spell that targets Speedball, he gets +2/+2 until end of turn. You may choose new targets for that spell."),
    )
}
