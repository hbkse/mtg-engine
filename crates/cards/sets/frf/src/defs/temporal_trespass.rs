use crate::ids::TEMPORAL_TRESPASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Temporal Trespass: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Take an extra turn after this one. Exile Temporal Trespass.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_TRESPASS, "Temporal Trespass", "{8}{U}{U}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
                Effect::exile(Objects::This),
            ]),
        )
}
