use crate::ids::DESPOTIC_SCEPTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Despotic Scepter: {T}: Destroy target permanent you own. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DESPOTIC_SCEPTER, "Despotic Scepter", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().you_own())],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target permanent you own. It can't be regenerated."),
    )
}
