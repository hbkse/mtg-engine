use crate::helpers::*;
use crate::ids::REVELSONG_HORN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Revelsong Horn: {1}, {T}, Tap an untapped creature you control: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REVELSONG_HORN, "Revelsong Horn", "{2}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::tap_matching(creatures_you_control(), 1),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{1}, {T}, Tap an untapped creature you control: Target creature gets +1/+1 until end of turn."),
    )
}
