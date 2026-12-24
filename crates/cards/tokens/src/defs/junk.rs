use mtg_engine_card_helpers::may_play_top;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

/// A Junk token (rule 111.10t): a colorless Junk artifact token with "{T},
/// Sacrifice this token: Exile the top card of your library. You may play
/// that card this turn. Activate only as a sorcery."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Junk", &["Junk"]).with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{T}, Sacrifice this artifact: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery."),
    )
}
