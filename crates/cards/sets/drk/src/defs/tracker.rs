use crate::helpers::*;
use crate::ids::TRACKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tracker: {G}{G}, {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRACKER, "Tracker", "{2}{G}", &["Human"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{G}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                deals_its(Objects::This, 0, Quantity::Power),
                deals_its(
                    Objects::Target(0),
                    DamageTo::Each(ObjectFilter::attached_self()),
                    Quantity::Power,
                ),
            ]),
        )
        .with_text("{G}{G}, {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature."),
    )
}
