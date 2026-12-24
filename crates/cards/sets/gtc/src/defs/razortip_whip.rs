use crate::helpers::*;
use crate::ids::RAZORTIP_WHIP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Razortip Whip: {1}, {T}: This artifact deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAZORTIP_WHIP, "Razortip Whip", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::damage(1, 0),
        )
        .with_text("{1}, {T}: This artifact deals 1 damage to target opponent or planeswalker."),
    )
}
