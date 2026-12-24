use crate::ids::TROSTANIS_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trostani's Judgment: Exile target creature, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TROSTANIS_JUDGMENT, "Trostani's Judgment", "{5}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::populate()]),
    )
}
