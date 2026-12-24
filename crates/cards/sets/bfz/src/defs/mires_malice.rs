use crate::helpers::*;
use crate::ids::MIRES_MALICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Mire's Malice: Target opponent discards two cards.
// Awaken 3—{5}{B} (If you cast this spell for {5}{B}, also put three +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIRES_MALICE, "Mire's Malice", "{3}{B}")
        .spell(
            vec![TargetSpec::opponent()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .awaken(3, "{5}{B}")
}
