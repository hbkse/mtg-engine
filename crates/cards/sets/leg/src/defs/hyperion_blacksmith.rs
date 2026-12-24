use crate::ids::HYPERION_BLACKSMITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hyperion Blacksmith: {T}: You may tap or untap target artifact an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPERION_BLACKSMITH,
        "Hyperion Blacksmith",
        "{1}{R}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{T}: You may tap or untap target artifact an opponent controls."),
    )
}
