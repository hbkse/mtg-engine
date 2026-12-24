use crate::helpers::may_play_top;
use crate::ids::YASMIN_KHAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Yasmin Khan: {T}: Exile the top card of your library. Until your next end step, you may play it.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YASMIN_KHAN,
        "Yasmin Khan",
        "{3}{R}",
        &["Human", "Detective"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            may_play_top(1, None, PlayUntil::YourNextEndStep),
        )
        .with_text(
            "{T}: Exile the top card of your library. Until your next end step, you may play it.",
        ),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
