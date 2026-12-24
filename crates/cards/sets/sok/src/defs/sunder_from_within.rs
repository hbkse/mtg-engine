use crate::ids::SUNDER_FROM_WITHIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Sunder from Within: Destroy target artifact or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUNDER_FROM_WITHIN, "Sunder from Within", "{2}{R}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Artifact, Land]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
