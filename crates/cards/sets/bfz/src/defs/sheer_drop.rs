use crate::ids::SHEER_DROP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sheer Drop: Destroy target tapped creature.
// Awaken 3—{5}{W} (If you cast this spell for {5}{W}, also put three +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHEER_DROP, "Sheer Drop", "{2}{W}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .awaken(3, "{5}{W}")
}
