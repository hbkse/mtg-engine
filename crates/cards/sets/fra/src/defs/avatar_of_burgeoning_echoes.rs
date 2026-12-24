use crate::helpers::*;
use crate::ids::AVATAR_OF_BURGEONING_ECHOES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avatar of Burgeoning Echoes: Landfall — Whenever a land you control enters, empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Planeswalkers you control have "[−10]: Put a +1/+1 counter on target creature for each land you control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_BURGEONING_ECHOES,
        "Avatar of Burgeoning Echoes",
        "{G}{U}",
        &["Avatar"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::empower_jace(2),
        )
        .with_text("Landfall — Whenever a land you control enters, empower Jace 2."),
    )
    .with_ability(planeswalkers_have(
        Ability::loyalty(
            -10,
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
        )
        .with_text("−10: Put a +1/+1 counter on target creature for each land you control."),
    ))
}
