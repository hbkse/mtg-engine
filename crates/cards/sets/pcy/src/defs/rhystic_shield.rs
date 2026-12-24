use crate::helpers::*;
use crate::ids::RHYSTIC_SHIELD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Rhystic Shield: Creatures you control get +0/+1 until end of turn. They get an additional +0/+2 until end of turn unless any player pays {2}.
pub fn card() -> CardDefinition {
    // "They": the creatures that got the first bonus (rule 611.2c).
    let pump = |toughness: i32| Effect::Pump {
        what: Objects::named("remembered"),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(toughness),
    };
    CardDefinition::instant(RHYSTIC_SHIELD, "Rhystic Shield", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call("remembered", Objects::Matching(creatures_you_control())),
            pump(1),
            unless_any_player_pays(cost("{2}"), pump(2)),
        ]),
    )
}
