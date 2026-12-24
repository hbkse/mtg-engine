use crate::ids::CLUTCH_OF_CURRENTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Clutch of Currents: Return target creature to its owner's hand.
// Awaken 3—{4}{U} (If you cast this spell for {4}{U}, also put three +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLUTCH_OF_CURRENTS, "Clutch of Currents", "{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .awaken(3, "{4}{U}")
}
