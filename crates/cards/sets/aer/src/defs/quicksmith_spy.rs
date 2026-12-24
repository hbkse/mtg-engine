use crate::ids::QUICKSMITH_SPY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quicksmith Spy: When this creature enters, target artifact you control gains "{T}: Draw a card" for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSMITH_SPY,
        "Quicksmith Spy",
        "{3}{U}",
        &["Human", "Artificer"],
        2,
        3,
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
                    kind: mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(
                        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1))
                            .with_text("{T}: Draw a card"),
                    )),
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, target artifact you control gains \"{T}: Draw a card\" for as long as you control this creature."),
    )
}
