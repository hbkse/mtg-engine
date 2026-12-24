use crate::helpers::*;
use crate::ids::HAUNTED_ONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Haunted One: Commander creatures you own have "Whenever this creature becomes tapped, it and other creatures you control that share a creature type with it each get +2/+0 and gain undying until end of turn." (When a creature with undying dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    let this = || ObjectFilter::permanent().among(Objects::This);
    let them = || {
        Objects::Matching(ObjectFilter::creature().any_of(vec![
        this(),
        ObjectFilter::permanent()
            .you_control()
            .shares(SharedQuality::CreatureType, this()),
    ]))
    };
    background(HAUNTED_ONE, "Haunted One", "{2}{B}").with_ability(commander_creatures_have(
    Ability::triggered(
        Trigger::becomes_tapped(ObjectFilter::attached_self()),
        vec![],
        Effect::seq(vec![
            Effect::call("them", them()),
            Effect::pump(Objects::named("them"), 2, 0),
            Effect::gain_ability(Objects::named("them"), Ability::undying()),
        ]),
    )
    .with_text("Whenever this creature becomes tapped, it and other creatures you control that share a creature type with it each get +2/+0 and gain undying until end of turn."),
))
}
