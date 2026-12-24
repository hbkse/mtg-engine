use crate::helpers::*;
use crate::ids::PIRACY_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Piracy Charm: Choose one —
// • Target creature gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)
// • Target creature gets +2/-1 until end of turn.
// • Target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIRACY_CHARM, "Piracy Charm", "{U}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Islandwalk),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 2, -1)),
        (
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        ),
    ])
}
