use crate::ids::FASCINATION;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Fascination: Choose one —
// • Each player draws X cards.
// • Each player mills X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FASCINATION, "Fascination", "{X}{U}{U}").modal(vec![
        (
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::X,
            },
        ),
        (
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::X,
            },
        ),
    ])
}
