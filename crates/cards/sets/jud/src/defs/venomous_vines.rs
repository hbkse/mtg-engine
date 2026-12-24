use crate::ids::VENOMOUS_VINES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venomous Vines: Destroy target enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENOMOUS_VINES, "Venomous Vines", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().enchanted(true),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
