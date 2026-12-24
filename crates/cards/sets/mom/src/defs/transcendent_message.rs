use crate::ids::TRANSCENDENT_MESSAGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Transcendent Message: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        TRANSCENDENT_MESSAGE,
        "Transcendent Message",
        "{X}{U}{U}{U}{U}",
    )
    .with_keywords(&[Keyword::Convoke])
    .spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::X,
        },
    )
}
