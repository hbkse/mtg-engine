use crate::helpers::*;
use crate::ids::PARADISE_PLUME;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Paradise Plume: As this artifact enters, choose a color.
// Whenever a player casts a spell of the chosen color, you may gain 1 life.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PARADISE_PLUME, "Paradise Plume", "{4}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().chosen_color()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(1)),
                },
            )
            .with_text("Whenever a player casts a spell of the chosen color, you may gain 1 life."),
        )
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor {
                count: Amount::Fixed(1),
            },
        )))
}
