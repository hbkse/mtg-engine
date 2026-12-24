use crate::helpers::{colors_spent, token};
use crate::ids::SWEEP_THE_SKIES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Sweep the Skies: Converge — Create a 1/1 colorless Thopter artifact creature token with flying for each color of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWEEP_THE_SKIES, "Sweep the Skies", "{X}{U}{U}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("mh2", token_ids::THOPTER_1_1_COLORLESS),
            colors_spent(),
        ),
    )
}
