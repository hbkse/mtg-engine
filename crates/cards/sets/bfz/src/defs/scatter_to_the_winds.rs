use crate::ids::SCATTER_TO_THE_WINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scatter to the Winds: Counter target spell.
// Awaken 3—{4}{U}{U} (If you cast this spell for {4}{U}{U}, also put three +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTER_TO_THE_WINDS, "Scatter to the Winds", "{1}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .awaken(3, "{4}{U}{U}")
}
