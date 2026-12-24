use crate::helpers::*;
use crate::ids::TEL_JILAD_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Tel-Jilad Justice: Destroy target artifact. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEL_JILAD_JUSTICE, "Tel-Jilad Justice", "{1}{G}").spell(
        vec![TargetSpec::object(artifact())],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(2)]),
    )
}
