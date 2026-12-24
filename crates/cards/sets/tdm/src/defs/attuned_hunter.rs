use crate::helpers::*;
use crate::ids::ATTUNED_HUNTER;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};

// Attuned Hunter: Trample
// Whenever one or more cards leave your graveyard during your turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATTUNED_HUNTER, "Attuned Hunter", "{2}{G}", &["Human", "Ranger"], 3, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(cards_leave_your_graveyard()),
                    condition: Condition::YourTurn,
                },
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever one or more cards leave your graveyard during your turn, put a +1/+1 counter on this creature."),
        )
}
