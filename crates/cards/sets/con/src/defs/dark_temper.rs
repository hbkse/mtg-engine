use crate::helpers::*;
use crate::ids::DARK_TEMPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Temper: Dark Temper deals 2 damage to target creature. If you control a black permanent, destroy the creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_TEMPER, "Dark Temper", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            you_control_one(ObjectFilter::permanent().color(Color::Black)),
            Effect::Destroy(Objects::Target(0)),
            Effect::damage(2, 0),
        ),
    )
}
