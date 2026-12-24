use crate::ids::DIAMOND_MARE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Diamond Mare: As this creature enters, choose a color. Whenever you cast a spell of the chosen color, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIAMOND_MARE, "Diamond Mare", "{2}", &["Horse"], 1, 3)
        .also_type(Artifact)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().chosen_color()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you cast a spell of the chosen color, you gain 1 life."),
        )
}
