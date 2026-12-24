use crate::helpers::*;
use crate::ids::AANGS_DEFENSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Aang's Defense: Target blocking creature you control gets +2/+2 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AANGS_DEFENSE, "Aang's Defense", "{W}").spell(
        vec![TargetSpec::object(creatures_you_control().is_blocking())],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::draw(1)]),
    )
}
