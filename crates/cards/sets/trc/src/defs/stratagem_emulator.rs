use crate::helpers::*;
use crate::ids::STRATAGEM_EMULATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Stratagem Emulator: When this creature dies, create X 1/1 colorless Borg artifact creature tokens, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRATAGEM_EMULATOR, "Stratagem Emulator", "{2}{W}", &["Borg"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            // Rule 603.10a: its power as it last existed on the battlefield.
            Ability::when_dies(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::BORG),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ))
            .with_text("When this creature dies, create X 1/1 colorless Borg artifact creature tokens, where X is its power."),
        )
}
