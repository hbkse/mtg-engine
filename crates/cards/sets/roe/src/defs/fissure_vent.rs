use crate::ids::FISSURE_VENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fissure Vent: Choose one or both —
// • Destroy target artifact.
// • Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FISSURE_VENT, "Fissure Vent", "{3}{R}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .not_supertype(Supertype::Basic),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
