use crate::ids::MASTER_OF_DEATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};

// Master of Death: When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// At the beginning of your upkeep, if this card is in your graveyard, you may pay 1 life. If you do, return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTER_OF_DEATH, "Master of Death", "{1}{U}{B}", &["Zombie", "Wizard"], 3, 1)
        .with_ability(
            Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, if this card is in your graveyard, you may pay 1 life. If you do, return it to your hand."),
        )
}
