use crate::ids::REND_SPIRIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rend Spirit: Destroy target Spirit.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REND_SPIRIT, "Rend Spirit", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Spirit"),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
