use crate::ids::THOPTER_ARCHITECT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thopter Architect: Whenever an artifact you control enters, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOPTER_ARCHITECT,
        "Thopter Architect",
        "{3}{W}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("Whenever an artifact you control enters, target creature gains flying until end of turn."),
    )
}
