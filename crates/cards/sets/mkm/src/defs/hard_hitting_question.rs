use crate::helpers::*;
use crate::ids::HARD_HITTING_QUESTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Hard-Hitting Question: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARD_HITTING_QUESTION, "Hard-Hitting Question", "{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(creature_or_planeswalker().opponent_controls()),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
