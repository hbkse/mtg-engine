use crate::helpers::*;
use crate::ids::INACTION_INJUNCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inaction Injunction: Detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INACTION_INJUNCTION, "Inaction Injunction", "{1}{U}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![Effect::detain(Objects::Target(0)), Effect::draw(1)]),
    )
}
