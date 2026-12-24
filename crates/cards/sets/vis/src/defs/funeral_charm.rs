use crate::helpers::*;
use crate::ids::FUNERAL_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Funeral Charm: Choose one —
// • Target player discards a card.
// • Target creature gets +2/-1 until end of turn.
// • Target creature gains swampwalk until end of turn. (It can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUNERAL_CHARM, "Funeral Charm", "{B}").modal(vec![
        (
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 2, -1)),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Swampwalk),
        ),
    ])
}
