use crate::helpers::{count, creatures_you_control};
use crate::ids::WINGED_PORTENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Winged Portent: Cleave {4}{G}{U} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Draw a card for each creature you control [with flying].
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINGED_PORTENT, "Winged Portent", "{1}{U}{U}")
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control().with_keyword(Keyword::Flying)),
            },
        )
        .with_cleave(
            "{4}{G}{U}",
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control()),
            },
        )
}
