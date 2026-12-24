use crate::ids::PART_THE_WATERVEIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Part the Waterveil: Take an extra turn after this one. Exile Part the Waterveil.
// Awaken 6—{6}{U}{U}{U} (If you cast this spell for {6}{U}{U}{U}, also put six +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PART_THE_WATERVEIL, "Part the Waterveil", "{4}{U}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        )
        .awaken(6, "{6}{U}{U}{U}")
}
