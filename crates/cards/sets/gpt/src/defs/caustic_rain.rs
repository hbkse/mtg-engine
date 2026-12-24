use crate::ids::CAUSTIC_RAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Caustic Rain: Exile target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAUSTIC_RAIN, "Caustic Rain", "{2}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
