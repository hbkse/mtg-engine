use crate::helpers::*;
use crate::ids::BREAK_DOWN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Break Down: Destroy target artifact or enchantment. Create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_DOWN, "Break Down", "{2}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("pip", token_ids::JUNK), 1),
        ]),
    )
}
