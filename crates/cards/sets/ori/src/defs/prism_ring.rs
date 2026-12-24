use crate::ids::PRISM_RING;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Prism Ring: As this artifact enters, choose a color.
// Whenever you cast a spell of the chosen color, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PRISM_RING, "Prism Ring", "{1}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().chosen_color()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you cast a spell of the chosen color, you gain 1 life."),
        )
}
