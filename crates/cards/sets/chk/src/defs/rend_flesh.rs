use crate::ids::REND_FLESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rend Flesh: Destroy target non-Spirit creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REND_FLESH, "Rend Flesh", "{2}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Spirit"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
