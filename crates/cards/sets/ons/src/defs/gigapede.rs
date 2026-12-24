use crate::helpers::*;
use crate::ids::GIGAPEDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gigapede: Shroud (This creature can't be the target of spells or abilities.)
// At the beginning of your upkeep, if this card is in your graveyard, you may discard a card. If you do, return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIGAPEDE, "Gigapede", "{3}{G}{G}", &["Insect"], 6, 1)
        .with_keywords(&[Keyword::Shroud])
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, if this card is in your graveyard, you may discard a card. If you do, return this card to your hand."),
        )
}
