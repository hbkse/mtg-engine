use crate::helpers::*;
use crate::ids::PEST_INFESTATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pest Infestation: Destroy up to X target artifacts and/or enchantments. Create twice X 1/1 black and green Pest creature tokens with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEST_INFESTATION, "Pest Infestation", "{X}{X}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment()).up_to_x()],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token(
                    "stx",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                Amount::Scaled(Box::new(Amount::X), 2),
            ),
        ]),
    )
}
