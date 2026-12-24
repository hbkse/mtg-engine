use crate::helpers::*;
use crate::ids::RALLY_TO_BATTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Rally to Battle: Creatures you control get +1/+3 until end of turn. Untap them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_TO_BATTLE, "Rally to Battle", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(3),
            },
            Effect::Untap(Objects::Matching(creatures_you_control())),
        ]),
    )
}
