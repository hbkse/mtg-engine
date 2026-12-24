use crate::ids::AVEN_MINDCENSOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Aven Mindcensor: Flash
// Flying
// If an opponent would search a library, that player searches the top four cards of that library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_MINDCENSOR,
        "Aven Mindcensor",
        "{2}{W}",
        &["Bird", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(
        mtg_engine_core::ability::StaticAbility::Replace {
            event: mtg_engine_core::ability::ProposedEvent::SearchLibrary {
                who: mtg_engine_core::ability::Who::Opponent,
                own_effect: false,
            },
            instead: mtg_engine_core::ability::Instead::SearchTopCards(4),
        },
    ))
}
