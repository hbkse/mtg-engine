use crate::helpers::*;
use crate::ids::{HANWEIR_BATTLEMENTS, HANWEIR_GARRISON, HANWEIR_THE_WRITHING_TOWNSHIP};
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Hanweir, the Writhing Township (the combined back face of Hanweir Garrison and Hanweir Battlements, rule 713.1):
// Trample, haste
// Whenever Hanweir attacks, create two 3/2 colorless Eldrazi Horror creature tokens that are tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANWEIR_THE_WRITHING_TOWNSHIP,
        "Hanweir, the Writhing Township",
        "",
        &["Eldrazi", "Ooze"],
        7,
        4,
    )
    .legendary()
    .meld_back_face([HANWEIR_GARRISON, HANWEIR_BATTLEMENTS])
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("emn", token_ids::ELDRAZI_HORROR)),
                count: 2.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: they enter attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever Hanweir attacks, create two 3/2 colorless Eldrazi Horror creature tokens that are tapped and attacking."),
    )
}
