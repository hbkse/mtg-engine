use crate::helpers::*;
use crate::ids::MOLTEN_INFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Molten Influence: Counter target instant or sorcery spell unless its controller has Molten Influence deal 4 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOLTEN_INFLUENCE, "Molten Influence", "{1}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        unless_damaged(PlayerRef::ControllerOfTarget(0), 4, Effect::counter(0)),
    )
}
