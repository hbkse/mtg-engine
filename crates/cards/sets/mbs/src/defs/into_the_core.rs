use crate::ids::INTO_THE_CORE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Into the Core: Exile two target artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THE_CORE, "Into the Core", "{2}{R}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                .exactly(Amount::Fixed(2)),
        ],
        Effect::exile(Objects::EachTarget),
    )
}
