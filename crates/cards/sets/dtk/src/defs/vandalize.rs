use crate::ids::VANDALIZE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vandalize: Choose one or both —
// • Destroy target artifact.
// • Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VANDALIZE, "Vandalize", "{4}{R}")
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
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
