use crate::ids::SHATTERSTORM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shatterstorm: Destroy all artifacts. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTERSTORM, "Shatterstorm", "{2}{R}{R}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    )
}
