use crate::ids::JUMP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jump: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUMP, "Jump", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
    )
}
