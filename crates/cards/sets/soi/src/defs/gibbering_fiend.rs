use crate::helpers::*;
use crate::ids::GIBBERING_FIEND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Gibbering Fiend: When this creature enters, it deals 1 damage to each opponent.
// Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIBBERING_FIEND, "Gibbering Fiend", "{1}{R}", &["Devil"], 2, 1)
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], damage_each_opponent(1))
                .with_text("When this creature enters, it deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                delirium(),
                vec![],
                // That player: the upkeep's player.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to that player."),
        )
}
