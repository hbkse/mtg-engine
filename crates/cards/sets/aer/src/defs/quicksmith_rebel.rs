use crate::ids::QUICKSMITH_REBEL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quicksmith Rebel: When this creature enters, target artifact you control gains "{T}: This artifact deals 2 damage to any target" for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSMITH_REBEL,
        "Quicksmith Rebel",
        "{3}{R}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            // Rule 611.2b: while you control this creature.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::activated(
                            vec![Cost::Tap],
                            vec![TargetSpec::any_target()],
                            Effect::damage(2, 0),
                        )
                        .with_text("{T}: This artifact deals 2 damage to any target"),
                    )),
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, target artifact you control gains \"{T}: This artifact deals 2 damage to any target\" for as long as you control this creature."),
    )
}
