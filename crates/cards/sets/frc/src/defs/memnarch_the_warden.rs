use crate::helpers::*;
use crate::ids::MEMNARCH_THE_WARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Memnarch, the Warden: Indestructible
// When Memnarch enters, create two 1/1 colorless Myr artifact creature tokens.
// Whenever Memnarch attacks, draw a card for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEMNARCH_THE_WARDEN,
        "Memnarch, the Warden",
        "{10}",
        &["Wizard"],
        8,
        9,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("frc", token_ids::MYR_1_1_COLORLESS),
            2,
        ))
        .with_text("When Memnarch enters, create two 1/1 colorless Myr artifact creature tokens."),
    )
    .with_ability(
        Ability::when_attacks(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: artifacts_you_control(),
        })
        .with_text("Whenever Memnarch attacks, draw a card for each artifact you control."),
    )
}
