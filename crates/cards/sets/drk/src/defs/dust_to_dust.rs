use crate::ids::DUST_TO_DUST;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dust to Dust: Exile two target artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DUST_TO_DUST, "Dust to Dust", "{1}{W}{W}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(Artifact))
                .exactly(Amount::Fixed(2)),
        ],
        Effect::exile(Objects::EachTarget),
    )
}
