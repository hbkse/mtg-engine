use crate::helpers::*;
use crate::ids::LICTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Lictor: Flash
// Pheromone Trail — When this creature enters, if a creature entered the battlefield under an opponent's control this turn, create a 3/3 green Tyranid Warrior creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LICTOR, "Lictor", "{3}{G}", &["Tyranid"], 3, 3)
        .with_keywords(&[Flash])
        .with_ability(
            // Rules 603.4 / 110.2: an intervening "if"; under an opponent's control as it entered.
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::happened_this_turn(
                    EventFilter::enters(ObjectFilter::creature()).by(Who::Opponent),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("40k", token_ids::TYRANID_WARRIOR),
                    Amount::Fixed(1),
                ),
            )
            .with_text("Pheromone Trail — When this creature enters, if a creature entered the battlefield under an opponent's control this turn, create a 3/3 green Tyranid Warrior creature token with trample."),
        )
}
