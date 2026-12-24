use crate::ids::BY_FORCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// By Force: Destroy X target artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BY_FORCE, "By Force", "{X}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                .exactly(Amount::X),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
