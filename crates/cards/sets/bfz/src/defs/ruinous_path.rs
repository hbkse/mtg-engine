use crate::ids::RUINOUS_PATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ruinous Path: Destroy target creature or planeswalker.
// Awaken 4—{5}{B}{B} (If you cast this spell for {5}{B}{B}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUINOUS_PATH, "Ruinous Path", "{1}{B}{B}")
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
        .awaken(4, "{5}{B}{B}")
}
