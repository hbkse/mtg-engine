use crate::helpers::*;
use crate::ids::CLOCKWORK_PERCUSSIONIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Clockwork Percussionist: Haste
// When this creature dies, exile the top card of your library. You may play it until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOCKWORK_PERCUSSIONIST,
        "Clockwork Percussionist",
        "{R}",
        &["Monkey", "Toy"],
        1,
        1,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_dies(may_play_top(1, None, PlayUntil::EndOfYourNextTurn)).with_text(
            "When this creature dies, exile the top card of your library. You may play it until the end of your next turn.",
        ),
    )
}
