use crate::helpers::*;
use crate::ids::LUREBOUND_SCARECROW;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lurebound Scarecrow: As this creature enters, choose a color.
// When you control no permanents of the chosen color, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUREBOUND_SCARECROW,
        "Lurebound Scarecrow",
        "{3}",
        &["Scarecrow"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(
        // Rules 603.8 / 607.2d: a state trigger, quiet while no color was
        // chosen.
        Ability::triggered(
            Trigger::State(Condition::All(vec![
                Condition::ColorChosen,
                Condition::Not(Box::new(you_control_one(
                    ObjectFilter::permanent().chosen_color(),
                ))),
            ])),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no permanents of the chosen color, sacrifice this creature."),
    )
}
