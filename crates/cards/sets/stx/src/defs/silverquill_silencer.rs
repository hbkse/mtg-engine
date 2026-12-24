use crate::ids::SILVERQUILL_SILENCER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Silverquill Silencer: As this creature enters, choose a nonland card name.
// Whenever an opponent casts a spell with the chosen name, they lose 3 life and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERQUILL_SILENCER, "Silverquill Silencer", "{W}{B}", &["Human", "Cleric"], 3, 2)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell().chosen_name()),
                vec![],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::ControllerOf(That::Triggering),
                        amount: Amount::Fixed(3),
                    },
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever an opponent casts a spell with the chosen name, they lose 3 life and you draw a card."),
        )
}
